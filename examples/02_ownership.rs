// บทที่ 2: Ownership — สิ่งที่ JS ไม่มี (JS ใช้ garbage collector)
// รัน: cargo run --example 02_ownership
//
// JS:
//   const a = "hello";
//   const b = a;          // ใช้ได้ทั้งคู่
//   console.log(a, b);

fn main() {
    // String อยู่บน heap มี "เจ้าของ" ได้คนเดียว
    let a = String::from("hello");
    let b = a; // ownership ย้าย (move) จาก a ไป b
    // println!("{a}"); // ❌ error: a ถูก move ไปแล้ว — ลองเปิดบรรทัดนี้ดู
    println!("b = {b}");

    // อยากได้ 2 ชุดจริงๆ ต้อง clone (คล้าย structuredClone)
    let c = b.clone();
    println!("b = {b}, c = {c}");

    // ตัวเลข/bool เป็น Copy type — copy อัตโนมัติเหมือน JS
    let x = 5;
    let y = x;
    println!("x = {x}, y = {y}");

    // ส่งเข้าฟังก์ชันก็ move เหมือนกัน
    let s = String::from("moved");
    take(s);
    // println!("{s}"); // ❌ s ไม่ใช่ของเราแล้ว

    // ถ้าฟังก์ชันคืนค่ากลับมา ownership ก็กลับมาด้วย
    let s2 = give_back(String::from("returned"));
    println!("{s2}");
}

fn take(s: String) {
    println!("take ได้รับ: {s}");
} // s ถูก drop (คืนหน่วยความจำ) ตรงนี้ทันที — ไม่ต้องรอ GC

fn give_back(s: String) -> String {
    s // ไม่มี `;` = return ค่านี้
}
