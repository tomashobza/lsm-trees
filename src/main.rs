struct Record {
    key: u32,
    value: u32,
}

struct KV {
    data: Vec<Record>,
}

impl KV {
    fn new() -> Self {
        Self { data: Vec::new() }
    }

    fn set(&mut self, key: u32, value: u32) {
        self.data.push(Record { key, value })
    }

    fn get(&self, key: u32) -> Option<u32> {
        for rec in self.data.iter().rev() {
            if rec.key == key {
                return Some(rec.value);
            }
        }

        None
    }
}

fn main() {
    let mut kv = KV::new();

    kv.set(1, 2);
    kv.set(1, 3);

    let found = kv.get(1);
    println!("{found:#?}")
}
