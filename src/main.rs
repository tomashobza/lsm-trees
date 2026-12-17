struct Record {
    key: u32,
    value: Option<u32>,
}

struct KV {
    data: Vec<Record>,
}

impl KV {
    fn new() -> Self {
        Self { data: Vec::new() }
    }

    fn set(&mut self, key: u32, value: u32) {
        self.data.push(Record {
            key,
            value: Some(value),
        });
    }

    fn delete(&mut self, key: u32) {
        self.data.push(Record { key, value: None });
    }

    fn get(&self, key: u32) -> Option<u32> {
        for rec in self.data.iter().rev() {
            if rec.key == key {
                return rec.value;
            }
        }

        None
    }
}

fn main() {
    let mut kv = KV::new();

    kv.set(1, 2);
    kv.set(1, 3);
    kv.delete(1);

    let found = kv.get(1);
    println!("{found:#?}");

    kv.set(1, 4);

    let found2 = kv.get(1);
    println!("{found2:#?}");
}
