use crate::crc32::crc32;

fn encode(data: &str) -> String {
    let enc = crc32(data.as_bytes());
    format!("{:08x} {}", enc, data)
}

fn ensure(data: &str) -> Option<String> {
    let Some((hex, cmd)) = data.split_once(" ") else {
        return None;
    };
    let awaited_hex = crc32(cmd.as_bytes());
    let saved_hex = u32::from_str_radix(hex, 16).ok()?;
    if awaited_hex == saved_hex {
        Some(cmd.to_string())
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn encode_ensure() {
        let cmd = "SET name Ivan";
        assert_eq!(ensure(encode(cmd).as_str()), Some(cmd.to_string()));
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
