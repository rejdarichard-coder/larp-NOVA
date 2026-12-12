//! AMD texture streaming policy. The GPU still owns live resources until
//! the existing submission fence and frame grace period have both passed.
use std::collections::VecDeque;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{Mutex, OnceLock, mpsc};

const MIB: u64 = 1 << 20;
static AMD: OnceLock<bool> = OnceLock::new();

pub(crate) fn init(amd: bool) {
    let _ = AMD.set(amd);
}

pub(crate) fn enabled(key: &str, flag: &'static OnceLock<bool>) -> bool {
    AMD.get() == Some(&true) && *flag.get_or_init(|| std::env::var(key).as_deref() == Ok("1"))
}

pub(crate) fn constants_first() -> bool {
    static FLAG: OnceLock<bool> = OnceLock::new();
    enabled("LARP_NEXT_ROOTS", &FLAG)
}

pub(crate) fn batch() -> bool {
    static FLAG: OnceLock<bool> = OnceLock::new();
    enabled("LARP_NEXT_RETIRE", &FLAG)
}

#[derive(Default)]
pub(crate) struct Pressure {
    constrained: bool,
    recovery: u8,
}

impl Pressure {
    fn update(&mut self, room: u64, reserve: u64, large: bool) -> bool {
        // Series X leaves extra room for bursts of larger assets.
        let guard = if large { 256 } else { 128 } * MIB;
        if room <= reserve + guard {
            self.constrained = true;
            self.recovery = 0;
        } else if self.constrained {
            if room >= reserve + guard + 256 * MIB {
                self.recovery += 1;
                if self.recovery == 30 {
                    self.constrained = false;
                    self.recovery = 0;
                }
            } else {
                self.recovery = 0;
            }
        }
        self.constrained
    }

    pub(crate) fn cap(&mut self, cap: u64, room: u64, reserve: u64, large: bool) -> u64 {
        static FLAG: OnceLock<bool> = OnceLock::new();
        if enabled("LARP_NEXT_BUDGET", &FLAG) && self.update(room, reserve, large) {
            cap.min(if large { 96 } else { 128 } * MIB)
        } else {
            cap
        }
    }
}

// Group releases with identical retirement criteria. Keep a running byte
// count instead of rescanning every dropped texture on every frame.
#[derive(Default)]
pub(crate) struct Retired {
    groups: VecDeque<(u64, u64, u64)>,
    pub(crate) bytes: u64,
}

impl Retired {
    pub(crate) fn record(&mut self, started: u64, frame: u64, bytes: u64) {
        self.bytes += bytes;
        if let Some((s, f, total)) = self.groups.back_mut()
            && (*s, *f) == (started, frame)
        {
            *total += bytes;
        } else {
            self.groups.push_back((started, frame, bytes));
        }
    }

    pub(crate) fn collect(&mut self, finished: u64, frame: u64, grace: u64) {
        while let Some(&(s, f, n)) = self.groups.front() {
            if finished < s || frame.saturating_sub(f) < grace {
                break;
            }
            self.bytes -= n;
            self.groups.pop_front();
        }
    }
}

type Block = Box<[u8]>;
const MAX: usize = 4 << 20;
const LIMIT: usize = 32 << 20;
#[derive(Default)]
struct Ready {
    blocks: VecDeque<Block>,
    bytes: usize,
}

impl Ready {
    fn take(&mut self, len: usize) -> Option<Block> {
        let i = self.blocks.iter().position(|b| b.len() == len)?;
        self.bytes -= len;
        self.blocks.swap_remove_back(i)
    }

    fn put(&mut self, block: Block) {
        while self.bytes + block.len() > LIMIT || self.blocks.len() >= 64 {
            self.bytes -= self.blocks.pop_front().unwrap().len();
        }
        self.bytes += block.len();
        self.blocks.push_back(block);
    }
}

static READY: Mutex<Ready> = Mutex::new(Ready {
    blocks: VecDeque::new(),
    bytes: 0,
});
static HITS: AtomicU64 = AtomicU64::new(0);
static MISSES: AtomicU64 = AtomicU64::new(0);

pub(crate) fn stats() -> (u64, u64) {
    (HITS.load(Relaxed), MISSES.load(Relaxed))
}

pub(crate) fn reads() -> bool {
    static FLAG: OnceLock<bool> = OnceLock::new();
    enabled("LARP_NEXT_READS", &FLAG)
}

fn eligible(len: usize) -> bool {
    (65536..=MAX).contains(&len) && reads()
}

pub(crate) fn allocate(len: usize) -> Block {
    if eligible(len) {
        if let Some(block) = READY.try_lock().ok().and_then(|mut ready| ready.take(len)) {
            HITS.fetch_add(1, Relaxed);
            return block;
        }
        MISSES.fetch_add(1, Relaxed);
    }
    vec![0; len].into_boxed_slice()
}

// Only called after the last storage Hold is gone. Never wait for space.
// Four queued blocks and one being cleared add at most 20 MiB.
pub(crate) fn recycle(block: Block) {
    static WORKER: OnceLock<Option<mpsc::SyncSender<Block>>> = OnceLock::new();
    if !eligible(block.len()) {
        return;
    }
    if let Some(tx) = WORKER.get_or_init(|| {
        let (tx, rx) = mpsc::sync_channel::<Block>(4);
        std::thread::Builder::new()
            .name("nova-clear".into())
            .spawn(move || {
                clear_worker(rx, &READY);
            })
            .ok()?;
        Some(tx)
    }) {
        let _ = tx.try_send(block);
    }
}

fn clear_worker(rx: mpsc::Receiver<Block>, ready: &Mutex<Ready>) {
    for mut b in rx {
        b.fill(0);
        ready.lock().unwrap_or_else(|e| e.into_inner()).put(b);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nova_pressure_hysteresis_and_profiles() {
        let mut p = Pressure::default();
        assert!(!p.update(700 * MIB, 512 * MIB, false));
        assert!(p.update(700 * MIB, 512 * MIB, true));
        for _ in 0..29 {
            assert!(p.update(1100 * MIB, 512 * MIB, true));
        }
        assert!(p.update(900 * MIB, 512 * MIB, true));
        for _ in 0..29 {
            assert!(p.update(1100 * MIB, 512 * MIB, true));
        }
        assert!(!p.update(1100 * MIB, 512 * MIB, true));
        assert!(p.update(0, 512 * MIB, false));
    }

    #[test]
    fn nova_retirement_matches_individual_releases() {
        let mut r = Retired::default();
        let mut reference = Vec::new();
        for frame in 1u64..1000 {
            for n in 1..48 {
                let s = frame * 8 + n / 10;
                r.record(s, frame, n);
                reference.push((s, frame, n));
            }
            let finished = (frame * 8).saturating_sub(36);
            r.collect(finished, frame, 3);
            reference.retain(|&(s, f, _)| finished < s || frame < f + 3);
            assert_eq!(r.bytes, reference.iter().map(|x| x.2).sum::<u64>());
            assert!(r.groups.len() < reference.len());
        }
    }

    #[test]
    fn nova_recycled_memory_is_zeroed_before_publication() {
        let ready = Mutex::new(Ready::default());
        let (tx, rx) = mpsc::sync_channel(1);
        tx.try_send(vec![0xab; 65537].into_boxed_slice()).unwrap();
        assert!(tx.try_send(vec![1; 65537].into_boxed_slice()).is_err());
        drop(tx);
        clear_worker(rx, &ready);
        let block = ready.into_inner().unwrap().take(65537).unwrap();
        assert!(block.iter().all(|&n| n == 0));
    }

    #[test]
    fn nova_exact_sizes_and_limits() {
        let mut q = Ready::default();
        for _ in 0..10 {
            q.put(vec![0; MAX].into_boxed_slice());
        }
        assert_eq!(q.bytes, LIMIT);
        assert!(q.take(MAX - 1).is_none());
        assert_eq!(q.take(MAX).unwrap().len(), MAX);
        for _ in 0..100 {
            q.put(vec![0; 65536].into_boxed_slice());
        }
        assert_eq!(q.blocks.len(), 64);
        assert_eq!(q.bytes, 64 * 65536);
    }
}
