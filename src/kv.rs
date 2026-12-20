#[derive(Debug)]
struct Record {
    key: String,
    value: Option<String>,
}

#[derive(Debug)]
pub struct KV {
    data: Vec<Record>,
}

impl KV {
    pub fn new() -> Self {
        Self { data: Vec::new() }
    }

    pub fn set(&mut self, key: &str, value: &str) {
        self.data.push(Record {
            key: String::from(key),
            value: Some(String::from(value)),
        });
    }

    pub fn delete(&mut self, key: &str) {
        self.data.push(Record {
            key: String::from(key),
            value: None,
        });
    }

    pub fn get(&self, key: &str) -> Option<String> {
        for rec in self.data.iter().rev() {
            if rec.key == key {
                return rec.value.clone();
            }
        }

        None
    }

    pub fn compact(&mut self) {
        // reverse the vec in-place
        self.data.reverse();
        // stable sort by key
        self.data.sort_by(|a, b| a.key.cmp(&b.key));
        // leave only first of each key (so the latest entry)
        self.data.dedup_by(|a, b| a.key == b.key);
        // drop all thombstones
        self.data.retain(|v| v.value.is_some())
    }
}

// tests

#[cfg(test)]
mod tests {
    use super::*; // pulls everything from src/kv.rs (even private fields!) into scope

    #[test]
    fn compact() {
        let mut kv = KV::new();
        kv.compact();
        assert_eq!(kv.get("hi"), None);
    }

    #[test]
    fn delete() {
        let mut kv = KV::new();
        kv.delete("hi");
        assert_eq!(kv.get("hi"), None);
    }

    #[test]
    fn set_and_get() {
        let mut kv = KV::new();
        kv.set("hi", "bye");
        assert_eq!(kv.get("hi"), Some(String::from("bye")));
    }

    #[test]
    fn doubleset_and_get() {
        let mut kv = KV::new();
        kv.set("hi", "smile");
        kv.set("hi", "bye");
        assert_eq!(kv.get("hi"), Some(String::from("bye")));
    }

    #[test]
    fn doubleset_and_delete() {
        let mut kv = KV::new();
        kv.set("hi", "smile");
        kv.set("hi", "bye");
        kv.delete("hi");
        assert_eq!(kv.get("hi"), None);
    }

    #[test]
    fn doubleset_and_compact() {
        let mut kv = KV::new();
        kv.set("hi", "smile");
        kv.set("hi", "bye");
        kv.compact();
        assert_eq!(kv.data.len(), 1);
        assert_eq!(kv.get("hi"), Some(String::from("bye")));
    }

    #[test]
    fn delete_and_compact() {
        let mut kv = KV::new();
        kv.set("hi", "smile");
        kv.set("hi", "bye");
        kv.delete("hi");
        kv.compact();
        assert_eq!(kv.get("hi"), None);
    }
}
