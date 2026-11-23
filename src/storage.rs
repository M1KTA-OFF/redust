use std::fmt::{Display, Formatter};
use std::io::Error;
use std::time::Duration;
use std::{fmt, io};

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
    IoError(io::ErrorKind),
    ForeignHeader,
    BrokenRecord(usize),
}

impl From<std::io::Error> for StoreError {
    fn from(err: Error) -> Self {
        StoreError::IoError(err.kind())
    }
}

impl Display for StoreError {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        match self {
            StoreError::WrongType => write!(
                f,
                "WrongType: Operation against a key holding the wrong kind of value"
            ),
            StoreError::IoError(e) => write!(f, "IoError: {e}"),
            StoreError::BrokenRecord(line) => write!(f, "Broken record on line: {line}"),
            StoreError::ForeignHeader => write!(f, "Foreign / damaged header in storage file"),
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum TtlState {
    NoKey,
    Inf,
    Present(Duration),
}

pub trait Storage {
    fn set(&mut self, key: String, value: Value) -> Result<(), StoreError>;
    fn get(&self, key: &str) -> Option<&Value>;
    fn del(&mut self, key: &str) -> Result<bool, StoreError>;
    fn incr(&mut self, key: &str) -> Result<i64, StoreError>;
    fn expire(&mut self, key: &str, ttl: Duration) -> Result<bool, StoreError>;
    fn ttl(&self, key: &str) -> TtlState;
    fn purge_expired(&mut self) -> usize;
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::store::Store;
    pub(crate) fn scenario(s: &mut dyn Storage) -> Result<(), StoreError> {
        // Checks that values sets, and we get back exactly what expected
        s.set("test".to_string(), Value::Int(10))?;
        s.set(
            "test_str".to_string(),
            Value::Str("Test string".to_string()),
        )?;
        assert_eq!(s.get("test"), Some(&Value::Int(10)));
        // Get of non exists key returns None
        assert!(s.get("test2").is_none());
        // Deletion of existing key returns true
        assert!(s.del("test")?);
        // Deletion of non-existing key returns false
        assert!(!s.del("test")?);
        // Incrementation of non-existing key, creates new and returns 1
        assert_eq!(s.incr("test"), Ok(1));
        // Incrementation of wrong type returns error
        assert_eq!(s.incr("test_str"), Err(StoreError::WrongType));
        // TTL on non-existing key returns NoKey
        assert_eq!(s.ttl("nan"), TtlState::NoKey);
        // TTL on key with expire gives Present with duration and not equal to zero
        s.expire("test_str", Duration::from_secs(100))?;
        assert!(matches!(s.ttl("test_str"), TtlState::Present(dur) if !dur.is_zero()));
        // TTL on key with no expiration returns Inf
        assert_eq!(s.ttl("test"), TtlState::Inf);
        Ok(())
    }
    #[test]
    fn store_passes_scenario() {
        assert_eq!(scenario(&mut Store::new()), Ok(()));
    }
}
