mod kv;
use kv::KV;

fn main() {
    let mut kv = KV::new();

    kv.set("hi", "bye");
    kv.set("hi", "lmao");
    kv.delete("hi");

    // let found = kv.get("hi");
    // println!("{found:#?}");

    kv.set("hey", "lol");

    // let found2 = kv.get("hey");
    // println!("{found2:#?}");

    print!("{kv:#?}");
    kv.compact();
    println!("\n=======\n");
    print!("{kv:#?}");

    // let found3 = kv.get("hi");

    // println!("{found3:#?}");
}
