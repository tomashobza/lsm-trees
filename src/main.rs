#[derive(Debug)]
struct Record {
    key: String,
    value: Option<String>,
}

#[derive(Debug)]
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

fn main() {
    let mut kv = KV::new();

    kv.set("hi", "bye");
    kv.set("hi", "lmao");
    kv.delete("hi");

    let found = kv.get("hi");
    // println!("{found:#?}");

    kv.set("hey", "lol");

    let found2 = kv.get("hey");
    // println!("{found2:#?}");

    print!("{kv:#?}");
    kv.compact();
    println!("\n=======\n");
    print!("{kv:#?}");

    let found3 = kv.get("hi");

    // println!("{found3:#?}");
}
