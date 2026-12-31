//! Finds a newer release on GitHub, downloads it, and swaps the program file for it.
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use windows::Win32::Networking::WinHttp::*;
use windows::Win32::Security::Cryptography::{BCRYPT_SHA256_ALG_HANDLE, BCryptHash};
use windows::core::{HSTRING, PCWSTR, w};

const LATEST: &str = "https://api.github.com/repos/leachou0/Tinderust/releases/latest";
const FILES: &str = "https://github.com/leachou0/Tinderust/releases/download/";
const ASSET: &str = "Tinderust.exe";
const LARGEST: u64 = 100_000_000;

/// Only test builds (`--features testing`) can point the app at other addresses, folders or versions.
#[cfg(feature = "testing")]
pub fn test_setting(name: &str) -> Option<String> { std::env::var(format!("TINDERUST_{name}")).ok() }
#[cfg(not(feature = "testing"))]
pub fn test_setting(_: &str) -> Option<String> { None }

pub fn version() -> String { test_setting("VERSION").unwrap_or_else(|| env!("CARGO_PKG_VERSION").into()) }

/// "v1.2.3" as numbers, so 0.10.0 counts as newer than 0.9.9.
fn numbers(version: &str) -> Option<[u32; 3]> {
    let mut parts = version.trim().trim_start_matches('v').split('.').map(|p| p.parse().ok());
    let found = [parts.next()??, parts.next()??, parts.next()??];
    parts.next().is_none().then_some(found)
}

#[derive(Clone, Debug, PartialEq)]
struct Release { version: String, url: String, size: u64, sha256: String }

/// The release in GitHub's answer, if it is newer than `current` and has everything needed to check the file.
fn newer(answer: &Value, current: &str, files: &str) -> Option<Release> {
    let version = answer["tag_name"].as_str()?.trim_start_matches('v');
    if numbers(version)? <= numbers(current)? { return None; }
    let asset = answer["assets"].as_array()?.iter().find(|a| a["name"] == ASSET)?;
    let url = asset["browser_download_url"].as_str().filter(|u| u.starts_with(files))?;
    let sha256 = asset["digest"].as_str()?.strip_prefix("sha256:").filter(|h| h.len() == 64)?;
    let size = asset["size"].as_u64().filter(|s| (1..=LARGEST).contains(s))?;
    Some(Release { version: version.into(), url: url.into(), size, sha256: sha256.to_lowercase() })
}

fn sha256(data: &[u8]) -> String {
    let mut hash = [0u8; 32];
    let status = unsafe { BCryptHash(BCRYPT_SHA256_ALG_HANDLE, None, data, &mut hash) };
    if status.is_err() { return String::new(); }
    hash.iter().map(|b| format!("{b:02x}")).collect()
}

struct Handle(*mut core::ffi::c_void);
impl Handle {
    fn new(h: *mut core::ffi::c_void) -> Result<Handle, String> { if h.is_null() { Err(offline(windows::core::Error::from_thread())) } else { Ok(Handle(h)) } }
}
impl Drop for Handle { fn drop(&mut self) { unsafe { let _ = WinHttpCloseHandle(self.0); } } }
fn offline(_: windows::core::Error) -> String { "GitHub could not be reached. Check your internet connection.".into() }

/// Downloads an address into memory. Windows checks the certificate, and never follows a redirect from https to http.
fn get(url: &str, limit: u64, progress: impl Fn(u64)) -> Result<Vec<u8>, String> {
    let (secure, rest) = match url.split_once("://") {
        Some(("https", rest)) => (true, rest),
        Some(("http", rest)) if cfg!(feature = "testing") => (false, rest),
        _ => return Err("The address is not secure.".into()),
    };
    let (host, path) = rest.split_once('/').unwrap_or((rest, ""));
    let (host, port) = match host.split_once(':') { Some((h, p)) => (h, p.parse().unwrap_or(0)), None => (host, if secure { 443 } else { 80 }) };
    unsafe {
        let session = Handle::new(WinHttpOpen(w!("Tinderust"), WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, PCWSTR::null(), PCWSTR::null(), 0))?;
        WinHttpSetTimeouts(session.0, 10_000, 10_000, 15_000, 15_000).map_err(offline)?;
        let server = Handle::new(WinHttpConnect(session.0, &HSTRING::from(host), port, 0))?;
        let flags = if secure { WINHTTP_FLAG_SECURE } else { WINHTTP_OPEN_REQUEST_FLAGS(0) };
        let request = Handle::new(WinHttpOpenRequest(server.0, w!("GET"), &HSTRING::from(format!("/{path}")), PCWSTR::null(), PCWSTR::null(), std::ptr::null(), flags))?;
        WinHttpSendRequest(request.0, None, None, 0, 0, 0).map_err(offline)?;
        WinHttpReceiveResponse(request.0, std::ptr::null_mut()).map_err(offline)?;
        let (mut status, mut length) = (0u32, 4u32);
        WinHttpQueryHeaders(request.0, WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER, PCWSTR::null(), Some(&mut status as *mut _ as _), &mut length, std::ptr::null_mut()).map_err(offline)?;
        if status != 200 { return Err(format!("GitHub answered with error {status}. Try again later.")); }
        let (mut data, mut part) = (Vec::new(), vec![0u8; 64 * 1024]);
        loop {
            let mut read = 0;
            WinHttpReadData(request.0, part.as_mut_ptr() as _, part.len() as u32, &mut read).map_err(offline)?;
            if read == 0 { return Ok(data); }
            data.extend_from_slice(&part[..read as usize]);
            if data.len() as u64 > limit { return Err("The download is larger than expected.".into()); }
            progress(data.len() as u64);
        }
    }
}

#[derive(Default)]
pub struct Updater { found: Mutex<Option<Release>>, ready: Mutex<Option<Vec<u8>>>, done: AtomicU64 }
impl Updater {
    /// Asks GitHub for the latest release. `version` is null when this one is up to date.
    pub fn check(&self) -> Result<Value, String> {
        let feed = test_setting("FEED");
        let answer = get(feed.as_deref().unwrap_or(LATEST), 2_000_000, |_| ())?;
        let answer = serde_json::from_slice(&answer).map_err(|_| "GitHub sent an answer that could not be read.")?;
        let files = if feed.is_some() { "http://127.0.0.1:" } else { FILES };
        let found = newer(&answer, &version(), files);
        let reply = json!({ "version": found.as_ref().map(|r| &r.version) });
        *self.found.lock().unwrap() = found;
        Ok(reply)
    }
    /// Downloads the release found before, and keeps it only if it is exactly the file GitHub lists.
    pub fn download(&self) -> Result<(), String> {
        let release = self.found.lock().unwrap().clone().ok_or("Check for updates first.")?;
        self.done.store(0, Relaxed);
        let data = get(&release.url, release.size, |n| self.done.store(n * 1000 / release.size, Relaxed))?;
        if data.len() as u64 != release.size || sha256(&data) != release.sha256 {
            return Err("The download was damaged, so it was not installed.".into());
        }
        *self.ready.lock().unwrap() = Some(data);
        Ok(())
    }
    /// From 0 to 1.
    pub fn progress(&self) -> f64 { self.done.load(Relaxed) as f64 / 1000.0 }
    /// Puts the download in place of the running program. The result can undo it.
    pub fn apply(&self) -> Result<Swap, String> {
        let data = self.ready.lock().unwrap().take().ok_or("Download the update first.")?;
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        swap(&exe, &data).inspect_err(|_| *self.ready.lock().unwrap() = Some(data)).map_err(|_| "This folder does not allow changes.".into())
    }
}

pub struct Swap { exe: PathBuf, old: Option<PathBuf> }
impl Swap {
    pub fn exe(&self) -> &Path { &self.exe }
    pub fn undo(self) {
        let _ = std::fs::remove_file(&self.exe);
        if let Some(old) = self.old { let _ = std::fs::rename(old, &self.exe); }
    }
}
fn beside(exe: &Path, end: &str) -> PathBuf {
    let mut name = exe.as_os_str().to_owned();
    name.push(end);
    name.into()
}
/// Writes a program file. Windows lets a running program be renamed but not replaced, so the old one steps aside.
pub fn swap(exe: &Path, data: &[u8]) -> std::io::Result<Swap> {
    use std::io::Write;
    let id = std::process::id();
    let (new, old) = (beside(exe, &format!(".{id}.new")), beside(exe, &format!(".{id}.old")));
    let written = std::fs::File::create(&new).and_then(|mut f| { f.write_all(data)?; f.sync_all() });
    let result = written.and_then(|_| {
        let had = exe.exists();
        if had { let _ = std::fs::remove_file(&old); std::fs::rename(exe, &old)?; }
        if let Err(e) = std::fs::rename(&new, exe) {
            if had { let _ = std::fs::rename(&old, exe); }
            return Err(e);
        }
        Ok(Swap { exe: exe.into(), old: had.then_some(old) })
    });
    if result.is_err() { let _ = std::fs::remove_file(&new); }
    result
}
/// Removes what earlier updates left next to the program. A copy that is still open stays until next time.
pub fn tidy(exe: &Path) {
    let (Some(folder), Some(name)) = (exe.parent(), exe.file_name().and_then(|n| n.to_str())) else { return };
    for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
        let file = entry.file_name();
        let Some(rest) = file.to_str().and_then(|f| f.strip_prefix(name)).and_then(|r| r.strip_prefix('.')) else { continue };
        let Some(id) = rest.strip_suffix(".old").or_else(|| rest.strip_suffix(".new")) else { continue };
        if !id.is_empty() && id.bytes().all(|b| b.is_ascii_digit()) { let _ = std::fs::remove_file(entry.path()); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn answer(tag: &str) -> Value {
        json!({ "tag_name": tag, "assets": [
            { "name": "Tinderust-Setup.exe", "size": 9, "digest": "sha256:00", "browser_download_url": "https://example.com/x" },
            { "name": "Tinderust.exe", "size": 5, "digest": format!("sha256:{}", "AB".repeat(32)), "browser_download_url": format!("{FILES}{tag}/Tinderust.exe") } ] })
    }
    #[test]
    fn only_a_newer_and_complete_release_counts() {
        assert!(numbers("0.10.0") > numbers("0.9.9"));
        for bad in ["", "1", "1.2", "1.2.3.4", "1.2.x", "1.2.3-beta"] { assert_eq!(numbers(bad), None, "{bad}"); }
        let found = newer(&answer("v0.10.0"), "0.9.9", FILES).unwrap();
        assert_eq!((found.version.as_str(), found.size, found.sha256), ("0.10.0", 5, "ab".repeat(32)));
        for (tag, current) in [("v0.9.9", "0.9.9"), ("v0.9.8", "0.9.9"), ("nightly", "0.9.9")] { assert_eq!(newer(&answer(tag), current, FILES), None, "{tag}"); }
        for (key, value) in [("digest", json!(null)), ("browser_download_url", json!("https://example.com/Tinderust.exe")), ("size", json!(0)), ("name", json!("other.exe"))] {
            let mut a = answer("v1.0.0");
            a["assets"][1][key] = value;
            assert_eq!(newer(&a, "0.9.9", FILES), None, "{key}");
        }
        assert_eq!(newer(&json!({ "message": "rate limit" }), "0.9.9", FILES), None);
    }
    #[test]
    fn hashes_match_the_standard() {
        assert_eq!(sha256(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    }
    #[test]
    fn a_program_is_swapped_undone_and_tidied() {
        let folder = std::env::temp_dir().join(format!("tinderust-swap-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let exe = folder.join("My app (2).exe");
        let read = || std::fs::read(&exe).unwrap();
        swap(&exe, b"one").unwrap();
        swap(&exe, b"two").unwrap().undo();
        assert_eq!(read(), b"one");
        swap(&exe, b"two").unwrap();
        let mine = folder.join("My app (2).exe.notes.old");
        std::fs::write(&mine, "keep").unwrap();
        tidy(&exe);
        assert_eq!(read(), b"two");
        assert!(mine.exists());
        assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 2);
        assert!(swap(&folder.join("missing").join("a.exe"), b"x").is_err());
        std::fs::remove_dir_all(&folder).unwrap();
    }
    #[test]
    fn plain_http_is_refused() {
        if !cfg!(feature = "testing") { assert!(get("http://github.com/", 10, |_| ()).is_err()); }
    }
}
