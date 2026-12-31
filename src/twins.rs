//! Finds files with exactly the same content.
use std::collections::HashMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use windows::Win32::Security::Cryptography::*;

struct Sha256(BCRYPT_HASH_HANDLE);
impl Sha256 {
    fn new() -> Option<Sha256> {
        let mut h = BCRYPT_HASH_HANDLE::default();
        unsafe { BCryptCreateHash(BCRYPT_SHA256_ALG_HANDLE, &mut h, None, None, 0) }.is_ok().then_some(Sha256(h))
    }
    fn add(&mut self, data: &[u8]) -> bool { unsafe { BCryptHashData(self.0, data, 0) }.is_ok() }
    fn finish(self) -> Option<[u8; 32]> {
        let mut out = [0; 32];
        unsafe { BCryptFinishHash(self.0, &mut out, 0) }.is_ok().then_some(out)
    }
}
impl Drop for Sha256 { fn drop(&mut self) { unsafe { let _ = BCryptDestroyHash(self.0); } } }

/// One search at a time. Starting another, or stopping, ends the one before.
#[derive(Default)]
pub struct Finder { turn: AtomicU64, done: AtomicU64, all: AtomicU64 }
const START: u64 = 64 << 10;

impl Finder {
    pub fn stop(&self) { self.turn.fetch_add(1, Relaxed); }
    pub fn progress(&self) -> f64 { self.done.load(Relaxed) as f64 / self.all.load(Relaxed).max(1) as f64 }

    /// Fingerprint of the first `limit` bytes. None if it cannot be read, or is not as long as it was in the list.
    fn hash(&self, path: &Path, size: u64, limit: u64, mine: u64) -> Option<[u8; 32]> {
        let want = size.min(limit);
        let (mut file, mut sum, mut part, mut read) = (std::fs::File::open(path).ok()?.take(want), Sha256::new()?, vec![0; 256 << 10], 0);
        loop {
            if self.turn.load(Relaxed) != mine { return None; }
            let n = file.read(&mut part).ok()?;
            if n == 0 { break; }
            if !sum.add(&part[..n]) { return None; }
            read += n as u64;
            self.done.fetch_add(n as u64, Relaxed);
        }
        if read == want { sum.finish() } else { None }
    }
    /// Groups of files with the same content. Only files of equal size are read, and the rest of a file only if its
    /// start is the same as another's. None when the search was stopped.
    pub fn find(&self, files: Vec<(u64, PathBuf, u64)>) -> Option<Vec<Vec<u64>>> {
        let mine = self.turn.fetch_add(1, Relaxed) + 1;
        let mut sizes: HashMap<u64, Vec<(u64, PathBuf)>> = HashMap::new();
        for (id, path, size) in files { if size > 0 { sizes.entry(size).or_default().push((id, path)); } }
        sizes.retain(|_, same| same.len() > 1);
        self.done.store(0, Relaxed);
        self.all.store(sizes.iter().map(|(size, same)| size * same.len() as u64).sum(), Relaxed);
        let mut found = Vec::new();
        for (size, same) in sizes {
            let mut starts: HashMap<[u8; 32], Vec<(u64, PathBuf)>> = HashMap::new();
            for (id, path) in same { if let Some(h) = self.hash(&path, size, START, mine) { starts.entry(h).or_default().push((id, path)); } }
            for same in starts.into_values().filter(|s| s.len() > 1) {
                if size <= START { found.push(same.into_iter().map(|f| f.0).collect()); continue; }
                let mut whole: HashMap<[u8; 32], Vec<u64>> = HashMap::new();
                for (id, path) in same { if let Some(h) = self.hash(&path, size, u64::MAX, mine) { whole.entry(h).or_default().push(id); } }
                found.extend(whole.into_values().filter(|s| s.len() > 1));
            }
            if self.turn.load(Relaxed) != mine { return None; }
        }
        Some(found)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_files_with_the_same_content_are_grouped() {
        let dir = std::env::temp_dir().join(format!("swipe-twins-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let long = vec![7u8; 200_000];
        let mut late = long.clone();
        late[199_999] = 8; // same size and same start, only the last byte differs
        let contents: [&[u8]; 9] = [b"same", b"same", b"diff", b"", b"", &long, &long, &late, b"longer than the list said"];
        let mut files: Vec<_> = contents.iter().enumerate().map(|(i, c)| {
            let path = dir.join(format!("{i}.bin"));
            std::fs::write(&path, c).unwrap();
            (i as u64, path, c.len() as u64)
        }).collect();
        files.push((9, dir.join("gone.bin"), 4));
        let finder = Finder::default();
        let mut found = finder.find(files).unwrap();
        for g in &mut found { g.sort(); }
        found.sort();
        assert_eq!(found, [vec![0, 1], vec![5, 6]]);
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn the_fingerprint_is_sha256() {
        let mut sum = Sha256::new().unwrap();
        assert!(sum.add(b"a") && sum.add(b"bc"));
        assert_eq!(sum.finish().unwrap()[..4], [0xba, 0x78, 0x16, 0xbf]);
    }
}
