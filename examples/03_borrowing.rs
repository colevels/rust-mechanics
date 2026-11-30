// บทที่ 3: Borrowing (&) — ยืมใช้โดยไม่เอา ownership
// รัน: cargo run --example 03_borrowing

fn main() {
    let text = String::from("hello world");

    // &text = ยืมอ่าน (immutable reference) ยืมได้หลายคนพร้อมกัน
    let len = length(&text);
    println!("'{text}' ยาว {len} ตัวอักษร"); // text ยังใช้ได้อยู่

    // &mut = ยืมเพื่อแก้ไข ได้ทีละคนเท่านั้น
    let mut greeting = String::from("hi");
    shout(&mut greeting);
    println!("{greeting}");

    // กฎสำคัญ: ณ เวลาหนึ่ง มีได้ "หลาย &" หรือ "หนึ่ง &mut" อย่างใดอย่างหนึ่ง
    let mut list = vec![1, 2, 3];
    let first = &list[0];
    // list.push(4); // ❌ ห้ามแก้ list ขณะที่ยังมีคนยืมอ่านอยู่
    println!("first = {first}");
    list.push(4); // ✅ ตรงนี้ได้ เพราะ first ไม่ถูกใช้แล้ว
    println!("{list:?}");

    // ใน JS ปัญหาแบบ "แก้ array ระหว่างวน loop" เกิดได้เงียบๆ
    // ใน Rust compiler จับให้ตั้งแต่ตอน build
}

fn length(s: &str) -> usize {
    s.len()
}

fn shout(s: &mut String) {
    s.push_str("!!!");
}
