//! Fingerprints and downloads with what Windows brings along, so the program stays small.
use windows::Win32::Networking::WinHttp::*;
use windows::Win32::Security::Cryptography::*;
use windows::core::{HSTRING, PCWSTR, w};

pub struct Sha256(BCRYPT_HASH_HANDLE);
impl Sha256 {
    pub fn new() -> Option<Sha256> {
        let mut h = BCRYPT_HASH_HANDLE::default();
        unsafe { BCryptCreateHash(BCRYPT_SHA256_ALG_HANDLE, &mut h, None, None, 0) }.is_ok().then_some(Sha256(h))
    }
    pub fn add(&mut self, data: &[u8]) -> bool { unsafe { BCryptHashData(self.0, data, 0) }.is_ok() }
    pub fn finish(self) -> Option<[u8; 32]> {
        let mut out = [0; 32];
        unsafe { BCryptFinishHash(self.0, &mut out, 0) }.is_ok().then_some(out)
    }
}
impl Drop for Sha256 { fn drop(&mut self) { unsafe { let _ = BCryptDestroyHash(self.0); } } }

struct Handle(*mut core::ffi::c_void);
impl Handle {
    fn new(h: *mut core::ffi::c_void) -> Result<Handle, String> { if h.is_null() { Err(offline(windows::core::Error::from_thread())) } else { Ok(Handle(h)) } }
}
impl Drop for Handle { fn drop(&mut self) { unsafe { let _ = WinHttpCloseHandle(self.0); } } }
fn offline(_: windows::core::Error) -> String { "GitHub could not be reached. Check your internet connection.".into() }

/// Downloads an address into memory. Windows checks the certificate, and never follows a redirect from https to http.
pub fn get(url: &str, limit: u64, progress: impl Fn(u64)) -> Result<Vec<u8>, String> {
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
