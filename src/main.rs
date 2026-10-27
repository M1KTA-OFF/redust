use std::time::Duration;
// REPL CLI
use redust::command::{Command, parse};
use redust::storage::{Storage, TtlState, Value};
use redust::store::Store;
fn main() {
    let mut store: Box<dyn Storage> = Box::new(Store::new());
    for line in std::io::stdin().lines() {
        let Ok(line) = line else {
            break;
        };
        let pr = parse(line.as_str());
        match pr {
            Ok(cmd) => match cmd {
                Command::Set(k, v) => {
                    store.set(k, Value::from(v));
                    println!("OK SET")
                }
                Command::Del(k) => {
                    let r = store.del(k.as_str()) as u8;
                    println!("(integer) {r}")
                }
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
                Command::Expire(k, dur) => {
                    println!("OK: {}", store.expire(&k, Duration::from_secs(dur)))
                }
            },
            Err(pe) => eprintln!("{pe}"),
        }
    }
}
