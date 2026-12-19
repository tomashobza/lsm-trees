use std::collections::HashSet;

struct Record {
    key: String,
    value: Option<String>,
}

struct KV {
    data: Vec<Record>,
}

impl KV {
    fn new() -> Self {
        Self { data: Vec::new() }
    }

    fn set(&mut self, key: &str, value: &str) {
        self.data.push(Record {
            key: String::from(key),
            value: Some(String::from(value)),
        });
    }

    fn delete(&mut self, key: &str) {
        self.data.push(Record {
            key: String::from(key),
            value: None,
        });
    }

    fn get(&self, key: &str) -> Option<String> {
        for rec in self.data.iter().rev() {
            if rec.key == key {
                return rec.value.clone();
            }
        }

        None
    }

    fn compact(&mut self) {
        let mut seen: HashSet<String> = HashSet::new();

        self.data.reverse();
        self.data.retain(|v| match &v.value {
            Some(_) => seen.insert(v.key.clone()),
            None => {
                seen.insert(v.key.clone());
                false
            }
        });
    }
}

fn main() {
    let mut kv = KV::new();

    kv.set("hi", "bye");
    kv.set("hi", "lmao");
    kv.delete("hi");

    let found = kv.get("hi");
    println!("{found:#?}");

    kv.set("hi", "lol");

    let found2 = kv.get("hi");
    println!("{found2:#?}");

    kv.compact();

    let found3 = kv.get("hi");

    println!("{found3:#?}");
}
