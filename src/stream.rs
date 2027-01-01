//! Linux only: the web view there plays nothing from the app's own address, because its player can only load from
//! the web. So videos and sounds come from a small server that only this computer can reach. Its address holds a
//! random key that changes with every start, so other programs cannot ask it for files.
use crate::app::App;
use std::{fs::File, io::{BufRead, BufReader, Read, Seek, SeekFrom, Write}, net::{Ipv4Addr, TcpListener, TcpStream}, sync::Arc, time::Duration};

/// Starts the server. Returns where it listens ("http://127.0.0.1:port") and the secret first part of every path.
pub fn start(app: Arc<App>) -> std::io::Result<(String, String)> {
    let mut random = [0u8; 16];
    File::open("/dev/urandom")?.read_exact(&mut random)?;
    let secret: String = random.iter().map(|b| format!("{b:02x}")).collect();
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
    let home = format!("http://{}", listener.local_addr()?);
    let key = secret.clone();
    std::thread::spawn(move || for guest in listener.incoming().flatten() {
        let (app, key) = (app.clone(), key.clone());
        let _ = std::thread::Builder::new().spawn(move || answer(&app, &key, guest));
    });
    Ok((home, secret))
}

/// "bytes=5-" or "bytes=5-9" as the first and last byte to send. None when it lies outside the file.
fn part(range: &str, size: u64) -> Option<(u64, u64)> {
    let (from, to) = range.trim().strip_prefix("bytes=")?.split_once('-')?;
    let (from, to) = match from {
        "" => (size.saturating_sub(to.parse().ok()?), size.checked_sub(1)?),
        _ => (from.parse().ok()?, to.parse().unwrap_or(u64::MAX).min(size.checked_sub(1)?)),
    };
    (from <= to).then_some((from, to))
}

fn answer(app: &App, key: &str, mut guest: TcpStream) -> std::io::Result<()> {
    guest.set_read_timeout(Some(Duration::from_secs(10)))?;
    let mut head = BufReader::new(guest.try_clone()?.take(16 << 10));
    let (mut first, mut range) = (String::new(), None);
    head.read_line(&mut first)?;
    loop {
        let mut line = String::new();
        if head.read_line(&mut line)? == 0 || line.trim().is_empty() { break; }
        if let Some((name, value)) = line.split_once(':') && name.eq_ignore_ascii_case("range") { range = Some(value.trim().to_string()); }
    }
    let refuse = |mut guest: TcpStream| guest.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
    let mut words = first.split(' ');
    let (method, address) = (words.next().unwrap_or(""), words.next().unwrap_or(""));
    let Some(query) = address.strip_prefix('/').and_then(|a| a.strip_prefix(key)).and_then(|a| a.strip_prefix("/raw?")) else { return refuse(guest) };
    let number = |name: &str| query.split('&').filter_map(|p| p.split_once('=')).find(|p| p.0 == name).and_then(|p| p.1.parse().ok()).unwrap_or(0u64);
    let Ok((path, mime)) = app.media(number("sid"), number("id")) else { return refuse(guest) };
    if method != "GET" && method != "HEAD" { return refuse(guest); }
    let mut file = File::open(path)?;
    let size = file.metadata()?.len();
    let common = format!("Content-Type: {mime}\r\nAccept-Ranges: bytes\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nConnection: close\r\n");
    let (status, from, length) = match range.as_deref() {
        None => ("200 OK".to_string(), 0, size),
        Some(range) => match part(range, size) {
            Some((from, to)) => (format!("206 Partial Content\r\nContent-Range: bytes {from}-{to}/{size}"), from, to - from + 1),
            None => return guest.write_all(format!("HTTP/1.1 416 Range Not Satisfiable\r\nContent-Range: bytes */{size}\r\nContent-Length: 0\r\n{common}\r\n").as_bytes()),
        },
    };
    guest.write_all(format!("HTTP/1.1 {status}\r\nContent-Length: {length}\r\n{common}\r\n").as_bytes())?;
    if method == "GET" {
        file.seek(SeekFrom::Start(from))?;
        std::io::copy(&mut file.take(length), &mut guest)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ranges() {
        assert_eq!(part("bytes=0-", 10), Some((0, 9)));
        assert_eq!(part("bytes=3-5", 10), Some((3, 5)));
        assert_eq!(part("bytes=3-50", 10), Some((3, 9)));
        assert_eq!(part("bytes=-4", 10), Some((6, 9)));
        for bad in ["bytes=10-", "bytes=5-3", "bytes=x-", "5-9", ""] { assert_eq!(part(bad, 10), None, "{bad}"); }
        assert_eq!(part("bytes=0-", 0), None);
    }
    #[test]
    fn only_media_with_the_key() {
        let root = crate::sys::home().unwrap().join(format!(".swipe-stream-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let app = Arc::new(App::new(&root));
        let Ok(crate::app::Body::Json(demo)) = app.call("demo", &serde_json::json!({})) else { panic!("no demo files") };
        let find = |name: &str| demo["files"].as_array().unwrap().iter().find(|f| f["name"] == name).unwrap()["id"].as_u64().unwrap();
        let of = |name: &str| format!("raw?sid={}&id={}", demo["sid"], find(name));
        let (home, key) = start(app).unwrap();
        let ask = |path: String, range: &str| {
            let mut c = TcpStream::connect(home.strip_prefix("http://").unwrap()).unwrap();
            write!(c, "GET {path} HTTP/1.1\r\nHost: x\r\n{range}\r\n").unwrap();
            let mut all = Vec::new(); c.read_to_end(&mut all).unwrap();
            let end = all.windows(4).position(|w| w == b"\r\n\r\n").unwrap() + 4;
            (String::from_utf8_lossy(&all[..end]).to_string(), all[end..].to_vec())
        };
        let (head, whole) = ask(format!("/{key}/{}", of("lake ride.mp4")), "");
        assert!(head.starts_with("HTTP/1.1 200") && head.contains("video/mp4") && whole.len() > 1000, "{head}");
        let (head, some) = ask(format!("/{key}/{}", of("lake ride.mp4")), "Range: bytes=4-103\r\n");
        assert!(head.starts_with("HTTP/1.1 206") && head.contains(&format!("bytes 4-103/{}", whole.len())), "{head}");
        assert_eq!(some, whole[4..104]);
        for path in [format!("/{}", of("lake ride.mp4")), format!("/0000/{}", of("lake ride.mp4")), format!("/{key}/{}", of("export (4).csv")), format!("/{key}/raw?sid=1&id=999999"), format!("/{key}/../etc/passwd")] {
            assert!(ask(path.clone(), "").0.starts_with("HTTP/1.1 404"), "{path}");
        }
        std::fs::remove_dir_all(root).unwrap();
    }
}
