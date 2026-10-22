// REPL CLI
use redust::command::{Command, parse};
use redust::store::{Store, Value};
fn main() {
    let mut store = Store::new();
    for line in std::io::stdin().lines() {
        let Ok(line) = line else {
            break;
        };
        let pr = parse(line.as_str());
        match pr {
            Ok(cmd) => match cmd {
                Command::Set(k, v) => {
                    match v.parse::<i64>() {
                        Ok(v) => store.set(k, Value::Int(v)),
                        Err(_) => store.set(k, Value::Str(v)),
                    }
                    println!("OK SET")
                }
                Command::Del(k) => {
                    let r = store.del(k.as_str()) as u8;
                    println!("{r}")
                }
                Command::Get(k) => match store.get(k.as_str()) {
                    Some(v) => println!("OK: {v}"),
                    None => println!("OK: nil"),
                },
                Command::Incr(k) => match store.incr(&k) {
                    Ok(n) => println!("OK: {n}"),
                    Err(e) => eprintln!("{e}"),
                },
            },
            Err(pe) => eprintln!("{pe}"),
        }
    }
}
