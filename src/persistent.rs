use crate::command::{Command, ParseError, parse};
use crate::crc32::crc32;
use crate::storage::StoreError::BrokenRecord;
use crate::storage::{Storage, StoreError, TtlState, Value};
use crate::store::Store;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;
use std::time::Duration;
use std::{fs, io};

const HEADER: &str = "REDUST-AOF 1\n";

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

fn decode(piece: &str) -> Option<Command> {
    let mut ctx = piece.strip_suffix("\n")?;
    ctx = ensure(ctx)?;
    parse(ctx).ok()
}

fn replay(content: &str) -> Result<(Store, usize), StoreError> {
    let mut ctx: Store = Store::new();
    let mut content_len = 0;
    if content.is_empty() {
        return Ok((ctx, 0));
    }
    let clear = content
        .strip_prefix(HEADER)
        .ok_or(StoreError::ForeignHeader)?;
    content_len += HEADER.len();
    for (index, ln) in clear.split_inclusive("\n").enumerate() {
        match decode(ln) {
            Some(cmd) => {
                match cmd {
                    Command::Incr(key) => ctx.incr(key.as_str()).map(|_| ()),
                    Command::Set(key, value) => ctx.set(key, Value::from(value)).map(|_| ()),
                    Command::Del(key) => ctx.del(key.as_str()).map(|_| ()),
                    _ => Err(BrokenRecord(index + 2)),
                }?;
                content_len += ln.len();
            }
            None if content_len + ln.len() == content.len() => {}
            None => Err(BrokenRecord(index + 2))?,
        }
    }
    Ok((ctx, content_len))
}

pub struct Persistent {
    inner: Store,
    log: BufWriter<File>,
}

impl Persistent {
    pub fn open(path: &Path) -> Result<Persistent, StoreError> {
        let ctx: String = match fs::read_to_string(path) {
            Ok(ctx) => ctx,
            Err(e) if e.kind() == io::ErrorKind::NotFound => String::new(),
            Err(e) => Err(e)?,
        };
        let (store, ctx_size) = replay(ctx.as_str())?;
        let mut file = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)?;
        if ctx.len() > ctx_size {
            file.set_len(ctx_size as u64)?;
        }
        if ctx.is_empty() {
            file.write_all(HEADER.as_bytes())?;
            file.sync_all()?;
        }
        Ok(Persistent {
            inner: store,
            log: BufWriter::new(file),
        })
    }
    fn append(&mut self, line: &str) -> Result<(), StoreError> {
        self.log.write_all((encode(line) + "\n").as_bytes())?;
        self.log.flush()?;
        self.log.get_ref().sync_all()?;
        Ok(())
    }
}

impl Storage for Persistent {
    fn set(&mut self, key: String, mut value: Value) -> Result<(), StoreError> {
        if let Value::Str(s) = &mut value {
            s.retain(|c| c != '\n')
        }
        let log_line = format!("SET {} {}", key, value);
        self.inner.set(key, value)?;
        self.append(log_line.as_str())
    }
    fn get(&self, key: &str) -> Option<&Value> {
        self.inner.get(key)
    }
    fn del(&mut self, key: &str) -> Result<bool, StoreError> {
        let log_line = format!("DEL {}", key);
        let deleted = self.inner.del(key)?;
        if deleted {
            self.append(log_line.as_str())?;
        }
        Ok(deleted)
    }
    fn incr(&mut self, key: &str) -> Result<i64, StoreError> {
        let log_line = format!("INCR {}", key);
        let r = self.inner.incr(key)?;
        self.append(log_line.as_str())?;
        Ok(r)
    }
    fn expire(&mut self, key: &str, ttl: Duration) -> Result<bool, StoreError> {
        self.inner.expire(key, ttl)
    }
    fn ttl(&self, key: &str) -> TtlState {
        self.inner.ttl(key)
    }
    fn purge_expired(&mut self) -> usize {
        self.inner.purge_expired()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::StoreError::ForeignHeader;
    use std::path::PathBuf;
    use std::{env, process};

    fn tmp_log(name: &str) -> PathBuf {
        env::temp_dir().join(format!("redust_{}_{}.aof", process::id(), name))
    }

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
    #[test]
    fn replay_broken_mid() {
        let ctx = format!(
            "{HEADER}0f3b039c SET name Ivan\n0f3b031c SET name Iqan\n0f3b039c SET name Ivan"
        );
        assert_eq!(replay(ctx.as_str()).err(), Some(BrokenRecord(3)))
    }
    #[test]
    fn replay_foreign_header() {
        let ctx = "???????0f3b039c SET name Ivan\n0f3b031c SET name Iqan\n0f3b039c SET name Ivan";
        assert_eq!(replay(ctx).err(), Some(ForeignHeader))
    }
    #[test]
    fn replay_partial_write_fail() {
        let ctx =
            format!("{HEADER}0f3b039c SET name Ivan\n0f3b039c SET name Ivan\n0f3b039c SET na");
        let (_, size) = replay(ctx.as_str()).unwrap();
        assert_eq!(
            size,
            format!("{HEADER}0f3b039c SET name Ivan\n0f3b039c SET name Ivan\n").len()
        )
    }
    #[test]
    fn replay_header_exact_match() {
        let ctx = "REDUST-AOF 1\n0f3b039c SET name Ivan\n";
        assert!(replay(ctx).is_ok())
    }
    #[test]
    fn replay_full_path() {
        let ctx = "SET a 1\nINCR c\nINCR c\nDEL a";
        let tmp: Vec<String> = ctx.split("\n").map(encode).collect();
        let commands = format!("{HEADER}{}\n", tmp.join("\n"));
        let (store, size) = replay(commands.as_str()).unwrap();
        assert_eq!(store.get("a"), None);
        assert_eq!(store.get("c"), Some(&Value::Int(2)));
        assert_eq!(size, commands.len());
    }
    #[test]
    fn persistent_empty_file() {
        let path = tmp_log("empty_file");
        fs::remove_file(&path);
        let _ = Persistent::open(&path);
        assert_eq!(fs::read_to_string(path).unwrap().as_str(), HEADER)
    }
    #[test]
    fn persistent_reopen() {
        let path = tmp_log("reopen");
        fs::remove_file(&path);
        let _ = Persistent::open(&path);
        let _ = Persistent::open(&path);
        assert_eq!(fs::read_to_string(path).unwrap().as_str(), HEADER)
    }
    #[test]
    fn persistent_broken_record() {
        let path = tmp_log("broken_record");
        fs::remove_file(&path);
        let expected_len = format!("{}0f3b039c SET name Ivan\n", HEADER).as_str().len();
        fs::write(
            &path,
            format!("{}0f3b039c SET name Ivan\n0f3b031c SET name Iqan", HEADER),
        )
        .expect("File cannot be written");
        let _ = Persistent::open(&path);
        assert_eq!(fs::metadata(&path).unwrap().len(), expected_len as u64);
    }
    #[test]
    fn persistent_foreign_header() {
        let path = tmp_log("foreign_header");
        fs::remove_file(&path);
        fs::write(&path, "?????").expect("File cannot be written");
        assert_eq!(Persistent::open(&path).err().unwrap(), ForeignHeader)
    }

    #[test]
    fn persistence_full_path() -> Result<(), StoreError> {
        let path = tmp_log("ps_full_path");
        let _ = fs::remove_file(&path);
        let mut ps = Persistent::open(&path)?;
        ps.set("test".to_string(), Value::Int(10))?;
        ps.set("test1".to_string(), Value::Int(20))?;
        ps.del("test1")?;
        ps.incr("test2")?;
        ps.incr("test2")?;
        drop(ps);
        let ps = Persistent::open(&path)?;
        assert_eq!(ps.get("test"), Some(&Value::Int(10)));
        assert_eq!(ps.get("test1"), None);
        assert_eq!(ps.get("test2"), Some(&Value::Int(2)));
        Ok(())
    }

    #[test]
    fn contract_scenario() -> Result<(), StoreError> {
        let path = tmp_log("ps_c_scenario");
        let _ = fs::remove_file(&path);
        let mut ps = Persistent::open(&path)?;
        crate::storage::tests::scenario(&mut ps)?;
        drop(ps);
        Persistent::open(&path).map(|_| ())
    }
}
