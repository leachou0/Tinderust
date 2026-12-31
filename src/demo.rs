//! Throwaway files to practise on. Missing ones are recreated each time the demo is opened.
use std::path::Path;
use std::time::{Duration, SystemTime};

fn sound() -> Vec<u8> {
    const RATE: usize = 22050;
    let notes = [262.0, 330.0, 392.0, 523.0, 392.0, 440.0, 349.0, 330.0, 294.0, 392.0, 262.0];
    let step = RATE / 2;
    let n = notes.len() * step;
    let mut b = Vec::with_capacity(44 + n * 2);
    b.extend(b"RIFF"); b.extend((36 + n as u32 * 2).to_le_bytes()); b.extend(b"WAVEfmt ");
    for v in [16u32, 1 | 1 << 16, RATE as u32, RATE as u32 * 2, 2 | 16 << 16] { b.extend(v.to_le_bytes()); }
    b.extend(b"data"); b.extend((n as u32 * 2).to_le_bytes());
    for i in 0..n {
        let (t, fade) = (i as f32 / RATE as f32, 1.0 - (i % step) as f32 / step as f32);
        let w = std::f32::consts::TAU * notes[i / step] * t;
        b.extend((((w.sin() + 0.3 * (2.0 * w).sin()) * fade * fade * 9000.0) as i16).to_le_bytes());
    }
    b
}
fn pdf() -> Vec<u8> {
    let page = "BT /F1 34 Tf 60 740 Td (Invoice 0042) Tj /F1 15 Tf 0 -50 Td (1 x desk lamp            24.00) Tj 0 -26 Td (2 x light bulb            6.00) Tj 0 -40 Td (Total                        30.00) Tj ET 60 716 m 535 716 l S";
    let objects = [
        "<</Type/Catalog/Pages 2 0 R>>".to_string(),
        "<</Type/Pages/Kids[3 0 R]/Count 1>>".to_string(),
        "<</Type/Page/Parent 2 0 R/MediaBox[0 0 595 842]/Contents 4 0 R/Resources<</Font<</F1 5 0 R>>>>>>".to_string(),
        format!("<</Length {}>>stream\n{page}\nendstream", page.len()),
        "<</Type/Font/Subtype/Type1/BaseFont/Helvetica>>".to_string(),
    ];
    let mut out = String::from("%PDF-1.4\n");
    let mut xref = String::from("xref\n0 6\n0000000000 65535 f \n");
    for (i, o) in objects.iter().enumerate() {
        xref += &format!("{:010} 00000 n \n", out.len());
        out += &format!("{} 0 obj\n{o}\nendobj\n", i + 1);
    }
    let at = out.len();
    format!("{out}{xref}trailer<</Size 6/Root 1 0 R>>\nstartxref\n{at}\n%%EOF").into_bytes()
}

pub fn fill(dir: &Path) {
    let _ = std::fs::create_dir_all(dir);
    let files: [(&str, fn() -> Vec<u8>); 10] = [
        ("beach at noon.jpg", || include_bytes!("../assets/noon.jpg").to_vec()),
        ("lake ride.mp4", || include_bytes!("../assets/ride.mp4").to_vec()),
        ("voice memo 12.wav", sound),
        ("beach at noon (1).jpg", || include_bytes!("../assets/noon.jpg").to_vec()),
        ("invoice 0042.pdf", pdf),
        ("göl kenarı şubat.jpg", || include_bytes!("../assets/night.jpg").to_vec()),
        ("mom's [final] $5 receipt.txt", || b"CORNER BAKERY\n\n2 x simit        3.00\n1 x tea          2.00\n----------------------\nTotal           $5.00\n\nThank you. Come again.\n".to_vec()),
        ("export (4).csv", || b"date,item,amount\n2024-01-03,coffee,4.20\n2024-01-04,coffee,4.20\n2024-01-06,tea,2.10\n".to_vec()),
        ("printer-driver-setup.zip", || vec![7; 6 * 1024 * 1024]),
        ("saved page.html", || b"<h1>Saved page</h1>\n<script>document.title = \"this must never run\"</script>\n<p>Shown as plain text, not opened.</p>\n".to_vec()),
    ];
    for (i, (name, make)) in files.into_iter().enumerate() {
        let p = dir.join(name);
        if p.exists() || std::fs::write(&p, make()).is_err() { continue; }
        let when = SystemTime::now() - Duration::from_secs((i as u64 * 47 + 3) * 86400);
        if let Ok(f) = std::fs::File::options().write(true).open(&p) { let _ = f.set_modified(when); }
    }
}
