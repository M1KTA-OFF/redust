use std::collections::HashMap;
use std::fmt;
use std::fmt::{Display, Formatter};
use std::time::{Duration, Instant};

#[derive(Debug, PartialEq)]
pub enum Value {
    Str(String),
    Int(i64),
}

impl Display for Value {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        match self {
            Value::Str(s) => write!(f, "{}", s),
            Value::Int(i) => write!(f, "{}", i),
        }
    }
}

impl From<String> for Value {
    fn from(s: String) -> Self {
        match s.parse::<i64>() {
            Ok(v) => Self::Int(v),
            Err(_) => Self::Str(s),
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum StoreError {
    WrongType,
}

impl Display for StoreError {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        match self {
            StoreError::WrongType => write!(
                f,
                "WrongType: Operation against a key holding the wrong kind of value"
            ),
        }
    }
}

struct Entry {
    value: Value,
    expires_at: Option<Instant>,
}

impl Entry {
    fn is_expired(&self) -> bool {
        self.expires_at.is_some_and(|n| Instant::now() > n)
    }
}
#[derive(Debug, PartialEq)]
pub enum TtlState {
    NoKey,
    Inf,
    Present(Duration),
}

pub struct Store {
    items: HashMap<String, Entry>,
}

impl Store {
    pub fn new() -> Self {
        Self {
            items: HashMap::new(),
        }
    }

    pub fn set(&mut self, key: String, value: Value) {
        self.items.insert(
            key,
            Entry {
                value,
                expires_at: None,
            },
        );
    }
    pub fn get(&self, key: &str) -> Option<&Value> {
        self.items
            .get(key)
            .filter(|e| !e.is_expired())
            .map(|e| &e.value)
    }
    pub fn del(&mut self, key: &str) -> bool {
        self.evict_if_expire(key);
        self.items.remove(key).is_some()
    }
    pub fn incr(&mut self, key: &str) -> Result<i64, StoreError> {
        self.evict_if_expire(key);
        match self.items.get_mut(key).map(|n| &mut n.value) {
            None => {
                self.set(key.to_string(), Value::Int(1));
                Ok(1)
            }
            Some(Value::Int(n)) => {
                *n += 1;
                Ok(*n)
            }
            Some(Value::Str(_)) => Err(StoreError::WrongType),
        }
    }
    pub fn expire(&mut self, key: &str, ttl: Duration) -> bool {
        self.evict_if_expire(key);
        match self.items.get_mut(key) {
            Some(entry) => {
                entry.expires_at = Some(Instant::now() + ttl);
                true
            }
            None => false,
        }
    }
    pub fn ttl(&self, key: &str) -> TtlState {
        match self.items.get(key).filter(|e| !e.is_expired()) {
            Some(entry) => match entry.expires_at {
                None => TtlState::Inf,
                Some(t) => TtlState::Present(t - Instant::now()),
            },

            None => TtlState::NoKey,
        }
    }
    fn evict_if_expire(&mut self, key: &str) -> bool {
        match self.items.get(key) {
            Some(entry) if entry.is_expired() => {
                self.items.remove(key);
                true
            }
            _ => false,
        }
    }
    pub fn purge_expired(&mut self) -> usize {
        let e_before = self.items.len();
        self.items.retain(|_, e| !e.is_expired());
        e_before - self.items.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn value_print() {
        assert_eq!(format!("{}", Value::Int(5)), "5")
    }

    #[test]
    fn default_way() {
        let mut ctx = Store::new();
        ctx.set("test".to_string(), Value::Str("123".to_string()));
        assert_eq!(ctx.get("test"), Some(&Value::Str("123".to_string())))
    }
    #[test]
    fn invalid_key() {
        let ctx = Store::new();
        assert_eq!(ctx.get("invalid"), None)
    }
    #[test]
    fn double_delete() {
        let mut ctx = Store::new();
        ctx.set("test".to_string(), Value::Int(10));
        assert!(ctx.del("test"));
        assert!(!ctx.del("test"))
    }
    #[test]
    fn override_equity() {
        let mut ctx = Store::new();
        ctx.set("test".to_string(), Value::Int(50));
        ctx.set("test".to_string(), Value::Int(100));
        assert_eq!(ctx.get("test"), Some(&Value::Int(100)))
    }
    #[test]
    fn incr_no_key() {
        let mut ctx = Store::new();
        assert_eq!(ctx.incr("test"), Ok(1));
        assert_eq!(ctx.get("test"), Some(&Value::Int(1)))
    }
    #[test]
    fn double_incr() {
        let mut ctx = Store::new();
        ctx.set("test".to_string(), Value::Int(10));
        assert_eq!(ctx.incr("test"), Ok(11));
        assert_eq!(ctx.incr("test"), Ok(12));
    }
    #[test]
    fn str_incr() {
        let mut ctx = Store::new();
        ctx.set("test".to_string(), Value::Str("Operation".to_string()));
        assert_eq!(ctx.incr("test"), Err(StoreError::WrongType))
    }

    #[test]
    fn from_int() {
        assert_eq!(Value::from(String::from("5")), Value::Int(5))
    }

    #[test]
    fn from_int_negative() {
        assert_eq!(Value::from(String::from("-5")), Value::Int(-5))
    }

    #[test]
    fn from_str() {
        assert_eq!(
            Value::from(String::from("abc")),
            Value::Str("abc".to_string())
        )
    }

    #[test]
    fn from_int_leading_zero() {
        assert_eq!(Value::from(String::from("007")), Value::Int(7))
    }

    #[test]
    fn ttl_expire_non_present() {
        let mut ctx = Store::new();
        assert_eq!(ctx.expire("test", Duration::from_secs(10)), false)
    }

    #[test]
    fn ttl_general() {
        let mut ctx = Store::new();
        ctx.set("test".to_string(), Value::Int(10));
        ctx.expire("test", Duration::from_millis(150));
        assert_eq!(ctx.get("test"), Some(&Value::Int(10)));
        std::thread::sleep(Duration::from_millis(200));
        assert_eq!(ctx.get("test"), None);
        assert_eq!(ctx.ttl("test"), TtlState::NoKey);
    }

    #[test]
    fn ttl_not_expired() {
        let mut ctx = Store::new();
        ctx.set("test".to_string(), Value::Int(10));
        ctx.expire("test", Duration::from_secs(10));
        assert!(matches!(ctx.ttl("test"), TtlState::Present(left) if !left.is_zero()));
    }
    #[test]
    fn ttl_inf() {
        let mut ctx = Store::new();
        ctx.set("test".to_string(), Value::Int(10));
        assert!(matches!(ctx.ttl("test"), TtlState::Inf));
    }
    #[test]
    fn set_overrides_ttl() {
        let mut ctx = Store::new();
        ctx.set("test".to_string(), Value::Int(10));
        ctx.expire("test", Duration::from_secs(10));
        ctx.set("test".to_string(), Value::Int(20));
        assert!(matches!(ctx.ttl("test"), TtlState::Inf));
    }

    #[test]
    fn incr_expired() {
        let mut ctx = Store::new();
        ctx.set("test".to_string(), Value::Int(10));
        ctx.expire("test", Duration::from_millis(100));
        std::thread::sleep(Duration::from_millis(110));
        assert_eq!(ctx.incr("test"), Ok(1));
    }

    #[test]
    fn del_expired() {
        let mut ctx = Store::new();
        ctx.set("test".to_string(), Value::Int(10));
        ctx.expire("test", Duration::from_millis(100));
        std::thread::sleep(Duration::from_millis(110));
        assert_eq!(ctx.del("test"), false);
    }

    #[test]
    fn expire_expired() {
        let mut ctx = Store::new();
        ctx.set("test".to_string(), Value::Int(10));
        ctx.expire("test", Duration::from_millis(100));
        std::thread::sleep(Duration::from_millis(110));
        assert_eq!(ctx.expire("test", Duration::from_millis(100)), false);
    }

    #[test]
    fn purge_expired_exact() {
        let mut ctx = Store::new();
        ctx.set("test".to_string(), Value::Int(10));
        ctx.set("test2".to_string(), Value::Int(20));
        ctx.expire("test", Duration::from_millis(100));
        std::thread::sleep(Duration::from_millis(110));
        assert_eq!(ctx.purge_expired(), 1)
    }
}
