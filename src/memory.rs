//! What the app remembers between starts: files the user kept, and how much was moved to the Recycle Bin in total.
use serde_json::{Map, Value, json};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

pub struct Memory { file: PathBuf, turn: Mutex<()> }

/// Folders are the same whatever their capital letters, except on Linux.
fn key(folder: &Path) -> String {
    let text = folder.to_string_lossy();
    if cfg!(target_os = "linux") { text.into_owned() } else { text.to_lowercase() }
}
/// Size and date say whether it is still the file the user decided on.
fn stamp(size: u64, mtime: u64) -> Value { json!([size, mtime]) }

impl Memory {
    pub fn new(data_dir: &Path) -> Memory { Memory { file: data_dir.join("memory.json"), turn: Mutex::new(()) } }
    fn read(&self) -> Map<String, Value> {
        std::fs::read(&self.file).ok().and_then(|t| serde_json::from_slice(&t).ok()).unwrap_or_default()
    }
    /// Reads the file again before every change, because a second copy of the app may have written to it.
    /// The new version replaces the old one in one step, so a power cut never leaves half a file.
    fn change<T>(&self, edit: impl FnOnce(&mut Map<String, Value>) -> (bool, T)) -> Result<T, String> {
        let _turn = self.turn.lock().unwrap();
        let mut all = self.read();
        let (changed, result) = edit(&mut all);
        if changed {
            let new = self.file.with_extension(format!("{}.new", std::process::id()));
            let saved = std::fs::write(&new, Value::Object(all).to_string()).and_then(|_| std::fs::rename(&new, &self.file));
            if saved.is_err() { let _ = std::fs::remove_file(&new); return Err("The list of kept files could not be saved.".into()); }
        }
        Ok(result)
    }

    pub fn keep(&self, folder: &Path, files: &[(String, u64, u64)]) -> Result<(), String> {
        self.change(|all| {
            let kept = all.entry("kept").or_insert_with(|| json!({}));
            if !kept.is_object() { *kept = json!({}); }
            let here = &mut kept[key(folder)];
            if !here.is_object() { *here = json!({}); }
            for (name, size, mtime) in files { here[name.as_str()] = stamp(*size, *mtime); }
            (!files.is_empty(), ())
        })
    }
    pub fn forget(&self, folder: &Path, names: &[String]) -> Result<(), String> {
        self.change(|all| {
            let Some(here) = all.get_mut("kept").and_then(|k| k.get_mut(key(folder))).and_then(Value::as_object_mut) else { return (false, ()) };
            let before = here.len();
            for name in names { here.remove(name); }
            (here.len() != before, ())
        })
    }
    /// The kept files of a folder. A file that changed since then is not among them, so it comes up again.
    pub fn kept(&self, folder: &Path) -> impl Fn(&str, u64, u64) -> bool + use<> {
        let here = self.read().get("kept").and_then(|k| k.get(key(folder))).cloned().unwrap_or_default();
        move |name, size, mtime| here.get(name).is_some_and(|s| *s == stamp(size, mtime))
    }
    pub fn total(&self) -> Value {
        let all = self.read();
        let n = |k: &str| all.get("total").and_then(|t| t[k].as_u64()).unwrap_or(0);
        json!({ "files": n("files"), "bytes": n("bytes") })
    }
    /// Adds a deleted file to the total, or takes one off again after an undo.
    pub fn count(&self, bytes: u64, back: bool) {
        let _ = self.change(|all| {
            let n = |k: &str| all.get("total").and_then(|t| t[k].as_u64()).unwrap_or(0);
            let step = |was: u64, by: u64| if back { was.saturating_sub(by) } else { was.saturating_add(by) };
            let total = json!({ "files": step(n("files"), 1), "bytes": step(n("bytes"), bytes) });
            all.insert("total".into(), total);
            (true, ())
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn kept_files_and_totals_survive_a_restart() {
        let dir = std::env::temp_dir().join(format!("swipe-memory-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let folder = Path::new(r"C:\Users\me\Downloads");
        let first = Memory::new(&dir);
        first.keep(folder, &[("a.txt".into(), 5, 100), ("şu.txt".into(), 6, 200)]).unwrap();
        first.count(10, false); first.count(7, false); first.count(10, true);
        let second = Memory::new(&dir);
        // Linux tells capital and small letters apart.
        let other = second.kept(Path::new(r"c:\users\ME\downloads"));
        assert_eq!(other("a.txt", 5, 100), !cfg!(target_os = "linux"));
        let kept = second.kept(folder);
        assert!(kept("a.txt", 5, 100) && kept("şu.txt", 6, 200));
        assert!(!kept("a.txt", 5, 101) && !kept("a.txt", 4, 100) && !kept("b.txt", 5, 100), "a changed file must come up again");
        assert!(!second.kept(Path::new(r"C:\other"))("a.txt", 5, 100));
        assert_eq!(second.total(), json!({ "files": 1, "bytes": 7 }));
        second.forget(folder, &["a.txt".into()]).unwrap();
        assert!(!first.kept(folder)("a.txt", 5, 100) && first.kept(folder)("şu.txt", 6, 200));
        std::fs::write(dir.join("memory.json"), "{ broken").unwrap();
        assert_eq!(first.total()["files"], 0);
        first.keep(folder, &[("a.txt".into(), 5, 100)]).unwrap();
        assert!(first.kept(folder)("a.txt", 5, 100));
        std::fs::remove_dir_all(dir).unwrap();
    }
}
