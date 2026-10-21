#[derive(Debug, PartialEq)]
pub enum Value {
    Str(String),
    Int(i64),
}

use std::collections::HashMap;

pub struct Store {
    items: HashMap<String, Value>,
}

impl Store {
    pub fn new() -> Self {
        Self {
            items: HashMap::new(),
        }
    }

    pub fn set(&mut self, key: String, value: Value) {
        self.items.insert(key, value);
    }
    pub fn get(&self, key: &str) -> Option<&Value> {
        self.items.get(key)
    }
    pub fn del(&mut self, key: &str) -> bool {
        self.items.remove(key).is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
