struct Record {
    key: u32,
    value: u32,
}

fn get(log: &Vec<Record>, key: u32) -> Option<u32> {
    for rec in log.iter().rev() {
        if rec.key == key {
            return Some(rec.value);
        }
    }

    return None;
}

fn main() {
    let mut log: Vec<Record> = Vec::new();

    log.push(Record { key: 1, value: 2 });
    log.push(Record { key: 1, value: 4 });

    let found = get(&log, 1);
    println!("{found:#?}")
}
