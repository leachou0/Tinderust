//! What a Mac and Linux have in common.
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex, mpsc};
use std::time::{Duration, Instant};

pub struct Error(pub String);
impl Error { pub fn message(&self) -> String { self.0.clone() } }
impl<T: ToString> From<T> for Error { fn from(e: T) -> Error { Error(e.to_string()) } }
pub type Result<T> = std::result::Result<T, Error>;

type Job = Box<dyn FnOnce() + Send>;
/// Threads fed from one queue.
#[derive(Clone)]
pub struct Pool(mpsc::Sender<Job>);
impl Pool {
    pub fn new(threads: usize) -> Pool {
        let (tx, rx) = mpsc::channel::<Job>();
        let rx = Arc::new(Mutex::new(rx));
        for _ in 0..threads {
            let rx = rx.clone();
            std::thread::spawn(move || loop {
                let job = rx.lock().unwrap().recv();
                match job { Ok(job) => super::with_memory(job), Err(_) => break }
            });
        }
        Pool(tx)
    }
    pub fn run(&self, job: impl FnOnce() + Send + 'static) { let _ = self.0.send(Box::new(job)); }
}

pub fn home() -> Option<PathBuf> { std::env::home_dir().filter(|h| h.is_absolute()) }

/// Moves a file without ever replacing another one. A plain rename would do that silently.
pub(super) fn move_to_free(from: &Path, to: &Path) -> std::io::Result<()> {
    use std::os::unix::ffi::OsStrExt;
    let text = |p: &Path| std::ffi::CString::new(p.as_os_str().as_bytes());
    let (from, to) = (text(from)?, text(to)?);
    #[cfg(target_os = "macos")]
    let done = unsafe { libc::renamex_np(from.as_ptr(), to.as_ptr(), libc::RENAME_EXCL) };
    #[cfg(target_os = "linux")]
    let done = unsafe { libc::syscall(libc::SYS_renameat2, libc::AT_FDCWD, from.as_ptr(), libc::AT_FDCWD, to.as_ptr(), libc::RENAME_NOREPLACE) };
    if done == 0 { return Ok(()); }
    let error = std::io::Error::last_os_error();
    if !matches!(error.raw_os_error(), Some(libc::EINVAL | libc::ENOSYS | libc::ENOTSUP)) { return Err(error); }
    // This drive cannot do it in one step. A second name for the same file also fails when the name is taken.
    if unsafe { libc::link(from.as_ptr(), to.as_ptr()) } != 0 { return Err(std::io::Error::last_os_error()); }
    if unsafe { libc::unlink(from.as_ptr()) } != 0 {
        let error = std::io::Error::last_os_error();
        unsafe { libc::unlink(to.as_ptr()); } // the first name is still there
        return Err(error);
    }
    Ok(())
}

pub fn restore(bin_path: &Path, original: &Path) -> std::result::Result<(), String> {
    use std::io::ErrorKind::{AlreadyExists, NotFound, PermissionDenied};
    move_to_free(bin_path, original).map_err(|e| match e.kind() {
        NotFound => "It is no longer in the Recycle Bin.".into(),
        AlreadyExists => "Another file now has that name. Restore it from the Recycle Bin.".into(),
        PermissionDenied => "Windows denied access to it.".into(),
        _ => e.to_string(),
    })?;
    if let Some(note) = super::note_for(bin_path) { let _ = std::fs::remove_file(note); }
    Ok(())
}
/// Names and bytes of everything inside a folder, without following links.
pub(super) fn weigh(folder: &Path) -> std::io::Result<(u64, u64)> {
    fn bytes(m: &std::fs::Metadata, path: &Path) -> u64 {
        if !m.is_dir() { return m.len(); }
        std::fs::read_dir(path).into_iter().flatten().flatten().filter_map(|e| Some(bytes(&e.metadata().ok()?, &e.path()))).sum()
    }
    let (mut items, mut all) = (0, 0);
    for entry in std::fs::read_dir(folder)?.flatten() {
        if entry.file_name() == ".DS_Store" { continue; }
        items += 1;
        if let Ok(m) = entry.metadata() { all += bytes(&m, &entry.path()); }
    }
    Ok((items, all))
}

// Test builds never touch the real bin. They make one up from TINDERUST_BIN ("items,bytes") and
// the files this run deleted itself, and remove only those. TINDERUST_STUCK makes emptying fail.
#[cfg(feature = "testing")]
mod made_up {
    use super::*;
    static MADE_UP: Mutex<Option<(u64, u64)>> = Mutex::new(None);
    pub fn bin_size(own: &[PathBuf]) -> std::result::Result<Option<(u64, u64)>, String> {
        let (items, bytes) = *MADE_UP.lock().unwrap().get_or_insert_with(|| {
            let text = crate::update::test_setting("BIN").unwrap_or_default();
            text.split_once(',').and_then(|(n, b)| Some((n.parse().ok()?, b.parse().ok()?))).unwrap_or_default()
        });
        let sizes: Vec<u64> = own.iter().filter_map(|p| Some(std::fs::metadata(p).ok()?.len())).collect();
        Ok(Some((items + sizes.len() as u64, bytes + sizes.iter().sum::<u64>())))
    }
    pub fn empty_bin(own: &[PathBuf]) -> std::result::Result<(), String> {
        std::thread::sleep(Duration::from_millis(700));
        if crate::update::test_setting("STUCK").is_some() { return Err("Made-up failure".into()); }
        *MADE_UP.lock().unwrap() = Some((0, 0));
        for file in own {
            let _ = std::fs::remove_file(file);
            if let Some(note) = crate::sys::note_for(file) { let _ = std::fs::remove_file(note); }
        }
        Ok(())
    }
}
#[cfg(feature = "testing")]
pub use made_up::*;

/// What a helper program prints, up to 256 KB. A damaged file can crash or hang the helper, never this app.
pub(super) fn output_of(command: &mut Command, limit: u64) -> Option<Vec<u8>> {
    use std::io::Read;
    let mut child = command.stdout(Stdio::piped()).stderr(Stdio::null()).spawn().ok()?;
    let out = child.stdout.take()?;
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let mut text = Vec::new();
        let _ = out.take(limit).read_to_end(&mut text);
        let _ = tx.send(text);
    });
    let text = rx.recv_timeout(Duration::from_secs(8)).ok();
    let _ = child.kill();
    let _ = child.wait();
    text.filter(|t| !t.is_empty())
}
pub(super) const TEXT_LIMIT: u64 = 256 << 10;

pub const READ_TEXT: &str = "--read-text";
/// Only the Windows version starts itself as a helper.
pub fn filter_text(_: &Path) -> Result<String> { Err("Not needed here.".into()) }

const AUTHOR: &str = "https://guns.lol/leachou0";
const RELEASE: &str = "https://github.com/leachou0/Tinderust/releases/latest";
/// The addresses are fixed, so the page cannot open anything else.
pub fn open_author() { super::open_address(AUTHOR); }
pub fn open_services() { super::open_address("https://github.com/leachou0/Services-Reimagined"); }
pub fn open_release() { super::open_address(RELEASE); }

/// Waits for another copy of this program to close, but not forever.
pub fn wait_for(process: u32) {
    let end = Instant::now() + Duration::from_secs(8);
    while process > 0 && Instant::now() < end && unsafe { libc::kill(process as i32, 0) } == 0 { std::thread::sleep(Duration::from_millis(50)); }
}
/// Lets a downloaded file be started.
pub fn make_program(file: &Path) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(file, std::fs::Permissions::from_mode(0o755))
}

pub struct Sha256(sha2::Sha256);
impl Sha256 {
    pub fn new() -> Option<Sha256> { Some(Sha256(sha2::Digest::new())) }
    pub fn add(&mut self, data: &[u8]) -> bool { sha2::Digest::update(&mut self.0, data); true }
    pub fn finish(self) -> Option<[u8; 32]> { Some(sha2::Digest::finalize(self.0).into()) }
}

/// Downloads an address into memory, over https only, also after a redirect.
pub fn get(url: &str, limit: u64, progress: impl Fn(u64)) -> std::result::Result<Vec<u8>, String> {
    use std::io::Read;
    let plain = cfg!(feature = "testing") && url.starts_with("http://127.0.0.1:");
    if !plain && !url.starts_with("https://") { return Err("The address is not secure.".into()); }
    let offline = || "GitHub could not be reached. Check your internet connection.".to_string();
    let agent: ureq::Agent = ureq::Agent::config_builder().https_only(!plain).user_agent("Tinderust")
        .timeout_resolve(Some(Duration::from_secs(10))).timeout_connect(Some(Duration::from_secs(10)))
        .timeout_recv_response(Some(Duration::from_secs(15))).build().into();
    let mut answer = agent.get(url).call().map_err(|e| match e {
        ureq::Error::StatusCode(status) => format!("GitHub answered with error {status}. Try again later."),
        _ => offline(),
    })?;
    let (mut data, mut part) = (Vec::new(), vec![0u8; 64 * 1024]);
    let mut body = answer.body_mut().as_reader();
    loop {
        let read = body.read(&mut part).map_err(|_| offline())?;
        if read == 0 { return Ok(data); }
        data.extend_from_slice(&part[..read]);
        if data.len() as u64 > limit { return Err("The download is larger than expected.".into()); }
        progress(data.len() as u64);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sys::{archive_list, bin_size, note_for, pdf_count, pdf_page, recycle, thumbnail};
    use std::fs;

    fn in_pool<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> T {
        let (tx, rx) = mpsc::channel();
        Pool::new(1).run(move || tx.send(f()).unwrap());
        rx.recv().unwrap()
    }
    /// In the user's own folder, because the Trash only takes files from the same drive.
    fn folder(tag: &str) -> PathBuf {
        let d = home().unwrap().join(format!(".tinderust-test-{}-{tag}", std::process::id()));
        fs::create_dir_all(&d).unwrap();
        d.canonicalize().unwrap()
    }

    #[test]
    fn odd_names_go_to_the_bin_and_come_back() {
        let d = folder("round");
        let long = format!("{}.txt", "ş".repeat(125)); // 254 bytes, close to the limit for a name
        for name in ["plain.txt", "mom's [final] $5 & more.txt", "göl kenarı şubat ✞.txt", "no extension", "100% \"a\"\\b\nnew line.txt", &long] {
            let p = d.join(name);
            fs::write(&p, name).unwrap();
            let q = p.clone();
            let bin = in_pool(move || recycle(&q)).unwrap().expect("no bin path");
            assert!(!p.exists() && bin.is_file(), "{name}: {bin:?}");
            if let Some(note) = note_for(&bin) { assert!(note.is_file()); }
            restore(&bin, &p).unwrap();
            assert_eq!(fs::read_to_string(&p).unwrap(), name);
            assert!(!bin.exists() && !note_for(&bin).is_some_and(|n| n.exists()));
        }
        fs::remove_dir_all(d).unwrap();
    }
    #[test]
    fn two_files_with_one_name_both_stay_in_the_bin() {
        let d = folder("same");
        let p = d.join("tinderust same name.txt");
        let bins: Vec<PathBuf> = ["one", "two", "three"].into_iter().map(|text| {
            fs::write(&p, text).unwrap();
            let q = p.clone();
            in_pool(move || recycle(&q)).unwrap().unwrap()
        }).collect();
        for (bin, text) in bins.iter().zip(["one", "two", "three"]) {
            assert_eq!(fs::read_to_string(bin).unwrap(), text);
            restore(bin, &p).unwrap();
            fs::remove_file(&p).unwrap();
        }
        fs::remove_dir_all(d).unwrap();
    }
    #[test]
    fn restore_never_overwrites() {
        let d = folder("over");
        let p = d.join("a.txt");
        fs::write(&p, "old").unwrap();
        let q = p.clone();
        let bin = in_pool(move || recycle(&q)).unwrap().unwrap();
        fs::write(&p, "new").unwrap();
        assert!(restore(&bin, &p).unwrap_err().contains("now has that name"));
        assert_eq!(fs::read_to_string(&p).unwrap(), "new");
        fs::remove_file(&p).unwrap();
        restore(&bin, &p).unwrap();
        assert!(restore(&bin, &p).unwrap_err().contains("no longer in"));
        fs::remove_dir_all(d).unwrap();
    }
    #[test]
    fn a_file_that_cannot_be_moved_stays() {
        use std::os::unix::fs::PermissionsExt;
        if unsafe { libc::geteuid() } == 0 { return; } // nothing is locked for root
        let d = folder("lock");
        let p = d.join("busy.txt");
        fs::write(&p, "x").unwrap();
        fs::set_permissions(&d, fs::Permissions::from_mode(0o555)).unwrap();
        let q = p.clone();
        let result = in_pool(move || recycle(&q));
        fs::set_permissions(&d, fs::Permissions::from_mode(0o755)).unwrap();
        assert!(result.is_err() && p.exists());
        fs::remove_dir_all(d).unwrap();
    }
    #[test]
    fn the_bin_counts_what_goes_in() {
        let d = folder("count");
        let p = d.join("weighed.bin");
        fs::write(&p, vec![1; 54321]).unwrap();
        let q = p.clone();
        let bin = in_pool(move || recycle(&q)).unwrap().unwrap();
        let (items, bytes) = bin_size(std::slice::from_ref(&bin)).unwrap().unwrap();
        assert!(items >= 1 && bytes >= 54321, "{items} {bytes}");
        restore(&bin, &p).unwrap();
        fs::remove_dir_all(d).unwrap();
    }
    #[test]
    fn archives_are_listed() {
        let d = folder("tar");
        fs::write(d.join("a.txt"), "x").unwrap();
        assert!(Command::new("tar").current_dir(&d).args(["-cf", "a.tar", "a.txt"]).status().unwrap().success());
        assert!(String::from_utf8(archive_list(&d.join("a.tar")).unwrap()).unwrap().contains("a.txt"));
        assert!(archive_list(&d.join("a.txt")).is_none());
        fs::remove_dir_all(d).unwrap();
    }
    #[test]
    fn pictures_and_pdfs_get_a_png() {
        let d = folder("thumb");
        crate::demo::fill(&d);
        let p = d.join("beach at noon.jpg");
        let (png, icon) = in_pool(move || thumbnail(&p, 256, false)).unwrap_or_else(|e| panic!("{}", e.0));
        assert!(png.starts_with(b"\x89PNG") && !icon);
        let pdf = d.join("invoice 0042.pdf");
        let (a, b, c) = (pdf.clone(), pdf.clone(), pdf);
        assert_eq!(in_pool(move || pdf_count(a)).unwrap_or_else(|e| panic!("{}", e.0)), 1);
        assert!(in_pool(move || pdf_page(b, 1)).is_err());
        assert!(in_pool(move || pdf_page(c, 0)).unwrap_or_else(|e| panic!("{}", e.0)).starts_with(b"\x89PNG"));
        fs::remove_dir_all(d).unwrap();
    }
    #[test]
    fn a_secure_page_is_downloaded() {
        let page = get("https://github.com/leachou0/Tinderust/releases/latest", 5_000_000, |_| ()).unwrap();
        assert!(page.len() > 1000);
        assert!(get("https://github.com/leachou0/Tinderust/releases/latest", 10, |_| ()).unwrap_err().contains("larger"));
    }
}
