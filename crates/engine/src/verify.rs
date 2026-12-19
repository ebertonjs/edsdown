//! Checks of a finished file before it is called done: the checksum the
//! site gives (pasted in the download window) and the shape of a ZIP or 7z
//! file (an archive that is cut short or has a hole is found here, not when
//! it is opened days later).

use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

use md5::Md5;
use sha1::Sha1;
use sha2::{Digest, Sha256, Sha512};

/// The checksum as typed or pasted: hex digits only, lower case, with a
/// known length (32 MD5, 40 SHA-1, 64 SHA-256, 128 SHA-512). "sha256:" or
/// "SHA-256 =" in front and spaces are allowed.
pub fn normalize_checksum(s: &str) -> Option<String> {
    let s = s.trim();
    let hex = match s.rfind([':', '=']) {
        Some(i) => &s[i + 1..],
        None => s,
    };
    let hex: String = hex.chars().filter(|c| !c.is_whitespace()).collect::<String>().to_ascii_lowercase();
    (matches!(hex.len(), 32 | 40 | 64 | 128) && hex.chars().all(|c| c.is_ascii_hexdigit())).then_some(hex)
}

/// The name of the hash a checksum of this length is.
pub fn checksum_kind(hex: &str) -> &'static str {
    match hex.len() {
        32 => "MD5",
        40 => "SHA-1",
        64 => "SHA-256",
        _ => "SHA-512",
    }
}

fn hash_with<D: Digest>(path: &Path) -> std::io::Result<String> {
    let mut f = std::fs::File::open(path)?;
    let mut h = D::new();
    let mut buf = vec![0u8; 1 << 20];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    Ok(h.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

/// The file's hash of the same kind as `expected`.
pub fn hash_file(path: &Path, expected: &str) -> std::io::Result<String> {
    match expected.len() {
        32 => hash_with::<Md5>(path),
        40 => hash_with::<Sha1>(path),
        64 => hash_with::<Sha256>(path),
        _ => hash_with::<Sha512>(path),
    }
}

/// Err with a plain message when the file is not the one of the checksum.
pub fn check_checksum(path: &Path, expected: &str) -> anyhow::Result<()> {
    let got = hash_file(path, expected)?;
    if got != expected {
        anyhow::bail!(
            "the file does not match its checksum ({} expected {}, got {}): download it again",
            checksum_kind(expected),
            expected,
            got
        );
    }
    Ok(())
}

fn u16_at(b: &[u8], o: usize) -> Option<u64> {
    b.get(o..o + 2).map(|x| u16::from_le_bytes([x[0], x[1]]) as u64)
}
fn u32_at(b: &[u8], o: usize) -> Option<u64> {
    b.get(o..o + 4).map(|x| u32::from_le_bytes([x[0], x[1], x[2], x[3]]) as u64)
}

/// Why a ZIP / 7z file can't be whole (None: it looks whole, or it is a
/// kind that is not checked). Only its shape is read, quickly: the list of
/// files at the end must be there and point inside the file.
pub fn archive_problem(path: &Path, name: &str) -> Option<&'static str> {
    let ext = crate::filename::extension(name);
    let mut f = std::fs::File::open(path).ok()?;
    let len = f.metadata().ok()?.len();
    match ext.as_str() {
        "zip" => zip_problem(&mut f, len),
        "7z" => seven_z_problem(&mut f, len),
        _ => None,
    }
}

fn zip_problem(f: &mut std::fs::File, len: u64) -> Option<&'static str> {
    let mut head = [0u8; 4];
    f.read_exact(&mut head).ok()?;
    if &head != b"PK\x03\x04" && &head != b"PK\x05\x06" {
        // a self-extracting or other kind of file named .zip: not ours to judge
        return None;
    }
    // the end record is in the last 64 KB (+ its 22 bytes)
    let tail_len = len.min(65_557);
    f.seek(SeekFrom::Start(len - tail_len)).ok()?;
    let mut tail = vec![0u8; tail_len as usize];
    f.read_exact(&mut tail).ok()?;
    let Some(end) = (0..tail.len().saturating_sub(21)).rev().find(|&i| tail[i..i + 4] == *b"PK\x05\x06") else {
        return Some("the end of the ZIP file is missing");
    };
    let entries = u16_at(&tail, end + 10)?;
    let dir_size = u32_at(&tail, end + 12)?;
    let dir_at = u32_at(&tail, end + 16)?;
    if entries == 0xFFFF || dir_size == 0xFFFF_FFFF || dir_at == 0xFFFF_FFFF {
        // ZIP64 (very big archives): its own records, not checked here
        return None;
    }
    let end_at = len - tail_len + end as u64;
    if dir_at + dir_size > end_at {
        return Some("the list of files of the ZIP points past its end");
    }
    // every file's header where the list says
    f.seek(SeekFrom::Start(dir_at)).ok()?;
    let mut dir = vec![0u8; dir_size.min(64 << 20) as usize];
    f.read_exact(&mut dir).ok()?;
    let mut o = 0usize;
    for _ in 0..entries {
        if dir.get(o..o + 4) != Some(b"PK\x01\x02") {
            return Some("the list of files of the ZIP is damaged");
        }
        let csize = u32_at(&dir, o + 20)?;
        let (n, x, c) = (u16_at(&dir, o + 28)?, u16_at(&dir, o + 30)?, u16_at(&dir, o + 32)?);
        let local = u32_at(&dir, o + 42)?;
        if csize != 0xFFFF_FFFF && local != 0xFFFF_FFFF {
            if local + 30 + csize > dir_at {
                return Some("a file inside the ZIP goes past its end");
            }
            let mut sig = [0u8; 4];
            if f.seek(SeekFrom::Start(local)).is_err() || f.read_exact(&mut sig).is_err() || &sig != b"PK\x03\x04" {
                return Some("a file inside the ZIP is missing (part of the download never came)");
            }
        }
        o += 46 + (n + x + c) as usize;
    }
    None
}

fn seven_z_problem(f: &mut std::fs::File, len: u64) -> Option<&'static str> {
    let mut h = [0u8; 32];
    f.read_exact(&mut h).ok()?;
    if h[..6] != [b'7', b'z', 0xBC, 0xAF, 0x27, 0x1C] {
        return None;
    }
    let next_at = u64::from_le_bytes(h[12..20].try_into().ok()?);
    let next_size = u64::from_le_bytes(h[20..28].try_into().ok()?);
    if next_at == 0 && next_size == 0 {
        return Some("the 7z file was never finished (its list of files is missing)");
    }
    if 32u64.checked_add(next_at).and_then(|x| x.checked_add(next_size)).is_none_or(|e| e > len) {
        return Some("the 7z file is cut short (its list of files is past its end)");
    }
    // the list itself must start like one (0x01 header or 0x17 packed header)
    if f.seek(SeekFrom::Start(32 + next_at)).is_err() {
        return None;
    }
    let mut b = [0u8; 1];
    if f.read_exact(&mut b).is_ok() && b[0] != 0x01 && b[0] != 0x17 {
        return Some("the 7z file is damaged (its list of files is not there)");
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn checksums() {
        assert_eq!(normalize_checksum("SHA-256: AB  cd").is_none(), true);
        let sha = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
        assert_eq!(normalize_checksum(&format!("sha256:{}", sha.to_uppercase())).as_deref(), Some(sha));
        assert_eq!(checksum_kind(sha), "SHA-256");
        let dir = std::env::temp_dir().join(format!("edsdown-verify-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("empty.bin");
        std::fs::File::create(&p).unwrap();
        assert!(check_checksum(&p, sha).is_ok());
        assert!(check_checksum(&p, "d41d8cd98f00b204e9800998ecf8427e").is_ok()); // MD5
        assert!(check_checksum(&p, "da39a3ee5e6b4b0d3255bfef95601890afd80709").is_ok()); // SHA-1
        assert!(check_checksum(&p, "00000000000000000000000000000000").is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A ZIP of two stored files, made by hand.
    fn tiny_zip() -> Vec<u8> {
        let mut out = Vec::new();
        let mut dir = Vec::new();
        for (name, data) in [("a.txt", &b"hello"[..]), ("b.txt", &b"world!"[..])] {
            let at = out.len() as u32;
            out.extend_from_slice(b"PK\x03\x04");
            out.extend_from_slice(&[20, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
            out.extend_from_slice(&0u32.to_le_bytes()); // crc (not checked)
            out.extend_from_slice(&(data.len() as u32).to_le_bytes());
            out.extend_from_slice(&(data.len() as u32).to_le_bytes());
            out.extend_from_slice(&(name.len() as u16).to_le_bytes());
            out.extend_from_slice(&0u16.to_le_bytes());
            out.extend_from_slice(name.as_bytes());
            out.extend_from_slice(data);
            dir.extend_from_slice(b"PK\x01\x02");
            dir.extend_from_slice(&[20, 0, 20, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
            dir.extend_from_slice(&0u32.to_le_bytes());
            dir.extend_from_slice(&(data.len() as u32).to_le_bytes());
            dir.extend_from_slice(&(data.len() as u32).to_le_bytes());
            dir.extend_from_slice(&(name.len() as u16).to_le_bytes());
            dir.extend_from_slice(&[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
            dir.extend_from_slice(&at.to_le_bytes());
            dir.extend_from_slice(name.as_bytes());
        }
        let dir_at = out.len() as u32;
        out.extend_from_slice(&dir);
        out.extend_from_slice(b"PK\x05\x06");
        out.extend_from_slice(&[0, 0, 0, 0, 2, 0, 2, 0]);
        out.extend_from_slice(&(dir.len() as u32).to_le_bytes());
        out.extend_from_slice(&dir_at.to_le_bytes());
        out.extend_from_slice(&[0, 0]);
        out
    }

    #[test]
    fn zip_shapes() {
        let dir = std::env::temp_dir().join(format!("edsdown-zip-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("x.part");
        let good = tiny_zip();
        std::fs::File::create(&p).unwrap().write_all(&good).unwrap();
        assert_eq!(archive_problem(&p, "x.zip"), None);
        // cut short
        std::fs::write(&p, &good[..good.len() - 30]).unwrap();
        assert!(archive_problem(&p, "x.zip").is_some());
        // a hole where the second file was (zeros, a part never written)
        let mut holed = good.clone();
        for b in &mut holed[40..50] {
            *b = 0;
        }
        std::fs::write(&p, &holed).unwrap();
        assert_eq!(archive_problem(&p, "x.zip"), Some("a file inside the ZIP is missing (part of the download never came)"));
        // other kinds are not judged
        assert_eq!(archive_problem(&p, "x.bin"), None);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
