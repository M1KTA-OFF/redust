use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::Duration;
// REPL CLI
use redust::command::{Command, parse};
use redust::persistent::Persistent;
use redust::storage::{Storage, StoreError, TtlState, Value};
use redust::store::Store;
fn main() -> Result<(), StoreError> {
    let mut args: HashMap<String, String> = HashMap::new();
    println!("Started!");
    let tmp: Vec<String> = std::env::args().collect();
    println!("{:?}", tmp);
    for (i, arg) in tmp.iter().enumerate() {
        if arg.starts_with("--") && tmp.len() > i + 1 && !tmp[i + 1].starts_with("--") {
            args.insert(arg.clone(), tmp[i + 1].clone());
        }
    }
    let mut store: Box<dyn Storage> = Box::new(Store::new());
    if args.contains_key("--aof") {
        let path_to_storage = PathBuf::from(args.get("--aof").unwrap());
        let ps = Persistent::open(&path_to_storage)?;
        store = Box::new(ps);
    };
    for line in std::io::stdin().lines() {
        let Ok(line) = line else {
            break;
        };
        let pr = parse(line.as_str());
        match pr {
            Ok(cmd) => match cmd {
                Command::Set(k, v) => match store.set(k, Value::from(v)) {
                    Ok(_) => println!("OK SET"),
                    Err(e) => eprintln!("{e}"),
                },
                Command::Del(k) => match store.del(k.as_str()) {
                    Ok(r) => println!("(integer) {}", r as u8),
                    Err(e) => eprintln!("{e}"),
                },
                Command::Get(k) => match store.get(k.as_str()) {
                    Some(v) => println!("OK: {v}"),
                    None => println!("OK: nil"),
                },
                Command::Incr(k) => match store.incr(&k) {
                    Ok(n) => println!("OK: {n}"),
                    Err(e) => eprintln!("{e}"),
                },
                Command::Ttl(k) => match store.ttl(&k) {
                    TtlState::NoKey => println!("OK: -2"),
                    TtlState::Inf => println!("OK: -1"),
                    TtlState::Present(dur) => println!("OK: {}", dur.as_secs()),
                },
                Command::Expire(k, dur) => match store.expire(&k, Duration::from_secs(dur)) {
                    Ok(r) => println!("OK: {}", r as u8),
                    Err(e) => eprintln!("{e}"),
                },
            },
            Err(pe) => eprintln!("{pe}"),
        }
    }
    Ok(())
}
