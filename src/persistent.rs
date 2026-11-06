use crate::crc32::crc32;
use crate::store::Store;
use std::fs::File;
use std::io::BufWriter;

fn encode(data: &str) -> String {
    let enc = crc32(data.as_bytes());
    format!("{:08x} {}", enc, data)
}

fn ensure(data: &str) -> Option<&str> {
    let (hex, cmd) = data
        .split_once(" ")
        .filter(|(hex, _)| hex.len() == 8 && hex.bytes().all(|b| b.is_ascii_hexdigit()))?;
    let awaited_hex = crc32(cmd.as_bytes());
    let saved_hex = u32::from_str_radix(hex, 16).ok()?;
    if awaited_hex == saved_hex {
        Some(cmd)
    } else {
        None
    }
}

pub struct Persistent {
    inner: Store,
    log: BufWriter<File>,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn encode_ensure() {
        let cmd = "SET name Ivan";
        assert_eq!(ensure(encode(cmd).as_str()), Some(cmd));
    }
    #[test]
    fn foreign_record() {
        assert_eq!(ensure("0f3b039c SET name Ivan"), Some("SET name Ivan"))
    }
    #[test]
    fn plus_reject() {
        assert_eq!(ensure("+f3b039c SET name Ivan"), None)
    }
    #[test]
    fn broken_record() {
        let broken_cmd = "0f3b039c SET name Ivam";
        assert_eq!(ensure(broken_cmd), None);
    }
    #[test]
    fn damaged_record() {
        let mut broken_cmd = "0f3b039cSET name Ivam";
        assert_eq!(ensure(broken_cmd), None);
        broken_cmd = "QWERTY";
        assert_eq!(ensure(broken_cmd), None);
    }
}
