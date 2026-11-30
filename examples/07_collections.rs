// บทที่ 7: Vec และ HashMap — แทน Array และ Object/Map
// รัน: cargo run --example 07_collections

use std::collections::HashMap;

fn main() {
    // const nums = [1, 2, 3]; nums.push(4);
    let mut nums = vec![1, 2, 3];
    nums.push(4);
    println!("{nums:?} length={}", nums.len());

    // nums[10] ใน JS ได้ undefined แต่ Rust จะ panic → ใช้ .get() ที่คืน Option
    println!("{:?} {:?}", nums.get(1), nums.get(10));

    // const scores = new Map(); scores.set("ada", 90);
    let mut scores: HashMap<&str, i32> = HashMap::new();
    scores.insert("ada", 90);
    scores.insert("linus", 85);

    // นับคำ — pattern ที่ใช้บ่อยมาก
    let text = "a b a c b a";
    let mut counts: HashMap<&str, usize> = HashMap::new();
    for word in text.split_whitespace() {
        *counts.entry(word).or_insert(0) += 1;
    }
    println!("{counts:?}");

    if let Some(s) = scores.get("ada") {
        println!("ada = {s}");
    }

    // String vs &str: String = เป็นเจ้าของ แก้ไขได้, &str = ยืมดูข้อความ
    let mut owned = String::from("hello");
    owned.push_str(", world");
    let slice: &str = &owned[0..5];
    println!("{owned} / {slice}");
}
