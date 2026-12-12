//! Five-second host present windows. No GPU readback or per-frame file I/O.
//! Count the pictures the Intel proxy reports sending, not monitor scanout.
#[derive(Default)]
pub(crate) struct Window {
    us: Vec<u64>,
    total: u64,
    pictures: u64,
    single: usize,
    unknown: usize,
    failed: usize,
    sequence: u64,
}

impl Window {
    pub(crate) fn sample(&mut self, us: u64, status: Option<(u32, bool)>) -> Option<String> {
        self.us.push(us);
        self.total += us;
        if let Some((sent, failed)) = status {
            self.pictures += u64::from(sent);
            self.single += usize::from(sent == 1);
            self.failed += usize::from(failed);
        } else {
            self.unknown += 1;
        }
        if self.total < 5_000_000 {
            return None;
        }
        self.sequence += 1;
        self.us.sort_unstable();
        let n = self.us.len();
        let at = |p: usize| self.us[(n * p).div_ceil(100) - 1];
        let fps = |count: u64| format!("{:.3}", count as f64 * 1e6 / self.total as f64);
        let sent = if self.unknown == 0 {
            fps(self.pictures)
        } else {
            String::new()
        };
        let over = |limit| n - self.us.partition_point(|&x| x <= limit);
        let row = format!(
            "{},{},{},{},{},{},{},{},{},{},{},{},{},{}",
            self.sequence,
            self.total,
            n,
            fps(n as u64),
            sent,
            at(50),
            at(95),
            at(99),
            at(100),
            over(50_000),
            over(100_000),
            self.single,
            self.unknown,
            self.failed
        );
        self.us.clear();
        self.total = 0;
        self.pictures = 0;
        self.single = 0;
        self.unknown = 0;
        self.failed = 0;
        Some(row)
    }
}

#[test]
fn nova_benchmark_separates_present_and_picture_rates() {
    let mut w = Window::default();
    for _ in 0..124 {
        assert!(w.sample(40_000, Some((2, false))).is_none());
    }
    assert_eq!(
        w.sample(40_000, Some((2, false))).unwrap(),
        "1,5000000,125,25.000,50.000,40000,40000,40000,40000,0,0,0,0,0"
    );
    assert!(w.sample(50_000, None).is_none());
    assert!(w.sample(100_000, Some((1, true))).is_none());
    assert_eq!(
        w.sample(4_850_000, Some((2, false))).unwrap(),
        "2,5000000,3,0.600,,100000,4850000,4850000,4850000,2,1,1,1,1"
    );
}

#[test]
fn nova_benchmark_nearest_rank_and_long_frame() {
    let mut w = Window::default();
    for _ in 0..94 {
        assert!(w.sample(40_000, Some((2, false))).is_none());
    }
    for _ in 0..5 {
        assert!(w.sample(60_000, Some((1, false))).is_none());
    }
    assert_eq!(
        w.sample(940_000, Some((2, false))).unwrap(),
        "1,5000000,100,20.000,39.000,40000,60000,60000,940000,6,1,5,0,0"
    );
}
