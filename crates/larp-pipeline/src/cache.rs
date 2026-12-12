use std::io::Write;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

use crate::Converter;

/// Identifies one conversion result.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CacheKey(blake3::Hash);

impl CacheKey {
    pub fn new(converter: &dyn Converter, input: &[u8]) -> Self {
        Self::from_parts(converter, &[input])
    }

    fn from_parts(converter: &dyn Converter, parts: &[&[u8]]) -> Self {
        let mut h = blake3::Hasher::new();
        h.update(converter.id().as_bytes());
        h.update(&[0]);
        h.update(&converter.version().to_le_bytes());
        for part in parts {
            h.update(part);
        }
        CacheKey(h.finalize())
    }

    pub fn to_hex(&self) -> String {
        self.0.to_hex().to_string()
    }
}

/// Content-addressed store under the user's cache directory.
#[derive(Debug, Clone)]
pub struct Cache {
    root: PathBuf,
}

impl Cache {
    /// Opens (creating) a cache at `root`. Refuses locations inside the repo.
    pub fn open(root: impl Into<PathBuf>) -> Result<Self> {
        let root = root.into();
        larp_core::ensure_outside_repo(&root)?;
        std::fs::create_dir_all(&root).with_context(|| format!("creating {}", root.display()))?;
        Ok(Cache { root })
    }

    pub fn path_for(&self, key: &CacheKey) -> PathBuf {
        let hex = key.to_hex();
        self.root.join(&hex[..2]).join(&hex[2..])
    }

    /// Returns the cached output for `input`, converting it first if needed.
    pub fn get_or_convert(&self, converter: &dyn Converter, input: &[u8]) -> Result<PathBuf> {
        self.get_or_convert_parts(converter, &[input])
    }

    /// The key hashes the concatenation exactly as before. Materialize it
    /// only when the converter needs a contiguous input on a miss.
    pub fn get_or_convert_parts(&self, converter: &dyn Converter, parts: &[&[u8]]) -> Result<PathBuf> {
        let looking = larp_tracy::zone!("cache: look up");
        let key = CacheKey::from_parts(converter, parts);
        let path = self.path_for(&key);
        let found = path.is_file();
        drop(looking);
        if found {
            tracing::trace!(converter = converter.id(), key = %key.to_hex(), "cache: hit");
            return Ok(path);
        }
        let joined;
        let input = match parts {
            [one] => *one,
            _ => {
                joined = parts.concat();
                joined.as_slice()
            }
        };
        let output = converter
            .convert(input)
            .with_context(|| format!("converter {} v{}", converter.id(), converter.version()))?;
        let _zone = larp_tracy::zone!("cache: write");
        let dir = path.parent().expect("hashed path has a parent");
        std::fs::create_dir_all(dir)?;
        // Write-then-rename so readers never see partial output.
        let tmp = tempfile_in(dir);
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&tmp)?;
        let written = file.write_all(&output);
        drop(file);
        let published = written.and_then(|()| std::fs::rename(&tmp, &path));
        if published.is_err() {
            let _ = std::fs::remove_file(&tmp);
        }
        published?;
        Ok(path)
    }
}

fn tempfile_in(dir: &Path) -> PathBuf {
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    dir.join(format!(".tmp-{}-{n}", std::process::id()))
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Echo;
    impl Converter for Echo {
        fn id(&self) -> &'static str { "nova.test" }
        fn version(&self) -> u32 { 2 }
        fn convert(&self, input: &[u8]) -> Result<Vec<u8>> { Ok(input.to_vec()) }
    }

    #[test]
    fn nova_split_cache_keys_match_original_wire_bytes() {
        let input: Vec<_> = (0..8193).map(|i| i as u8).collect();
        let mut original = b"nova.test\0".to_vec();
        original.extend(2u32.to_le_bytes());
        original.extend(&input);
        let expected = CacheKey(blake3::hash(&original));
        for i in [0, 1, 32, 67, 1023, 1024, 4096, 8193] {
            let (head, tail) = input.split_at(i);
            assert_eq!(CacheKey::from_parts(&Echo, &[head, &[], tail]), expected);
        }
        assert_eq!(CacheKey::new(&Echo, &input), expected);
    }

    #[test]
    fn nova_split_miss_and_flat_hit_share_file() {
        struct Count(std::sync::atomic::AtomicUsize);
        impl Converter for Count {
            fn id(&self) -> &'static str { "nova.disk" }
            fn version(&self) -> u32 { 1 }
            fn convert(&self, input: &[u8]) -> Result<Vec<u8>> {
                self.0.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                Ok(input.to_vec())
            }
        }
        let root = tempfile_in(&std::env::temp_dir());
        std::fs::create_dir(&root).unwrap();
        let cache = Cache { root: root.clone() };
        let counter = Count(Default::default());
        let path = cache.get_or_convert_parts(&counter, &[b"header", b"body"]).unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), b"headerbody");
        assert_eq!(cache.get_or_convert(&counter, b"headerbody").unwrap(), path);
        assert_eq!(counter.0.load(std::sync::atomic::Ordering::Relaxed), 1);
        let other = cache.get_or_convert(&counter, b"changed").unwrap();
        assert_ne!(path, other);
        assert_eq!(cache.get_or_convert_parts(&counter, &[b"chan", b"ged"]).unwrap(), other);
        assert_eq!(counter.0.load(std::sync::atomic::Ordering::Relaxed), 2);
        std::fs::remove_dir_all(root).unwrap();
    }
}
