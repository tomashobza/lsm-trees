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
