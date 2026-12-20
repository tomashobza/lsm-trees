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
    use rand::rngs::StdRng;
    use rand::{RngExt, SeedableRng};
    use std::collections::HashMap;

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

    #[test]
    fn random() {
        let mut rng = StdRng::seed_from_u64(42);

        let keys = ["a", "b", "c", "d", "e"];

        let mut kv = KV::new();
        let mut hset: HashMap<&str, String> = HashMap::new();

        for _ in 1..10000 {
            let op = rng.random_range(0..4);
            match op {
                0 => {
                    let key = keys[rng.random_range(0..5)];
                    let value = rng.random_range(0..100);
                    kv.set(key, &value.to_string());
                    hset.insert(key, value.to_string());
                }
                1 => {
                    let key = keys[rng.random_range(0..5)];
                    let retr = match hset.get(key) {
                        Some(v) => Some(String::from(v.clone())),
                        None => None,
                    };
                    assert_eq!(kv.get(key), retr);
                }
                2 => {
                    let key = keys[rng.random_range(0..5)];
                    kv.delete(key);
                    hset.remove(key);
                }
                3 => {
                    kv.compact();
                    assert_eq!(kv.data.len(), hset.len());
                }
                _ => unreachable!(),
            }

            for k in keys {
                assert_eq!(kv.get(k), hset.get(k).cloned());
            }
        }
    }
}
