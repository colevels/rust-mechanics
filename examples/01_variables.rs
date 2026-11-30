// บทที่ 1: ตัวแปรและชนิดข้อมูล
// รัน: cargo run --example 01_variables
//
// JS:
//   const name = "Rust";
//   let count = 0;
//   count += 1;

fn main() {
    // `let` ใน Rust = `const` ใน JS (เปลี่ยนค่าไม่ได้โดยปริยาย)
    let name = "Rust";

    // ต้องใส่ `mut` ถ้าอยากเปลี่ยนค่า = `let` ใน JS
    let mut count = 0;
    count += 1;

    // Rust มีชนิดข้อมูลตัวเลขหลายแบบ ต่างจาก JS ที่มีแค่ number
    let small: u8 = 255; // 0..=255
    let big: i64 = -9_000_000_000;
    let pi: f64 = 3.14159;

    // Shadowing: ประกาศชื่อเดิมซ้ำได้ (JS ทำไม่ได้ใน scope เดียวกัน)
    let input = "42";
    let input: i32 = input.parse().unwrap(); // แปลง string -> number คล้าย Number("42")

    // println! คือ console.log ส่วน {} คือ template `${}`
    println!("Hello {name}! count = {count}");
    println!("small={small} big={big} pi={pi:.2} input+1={}", input + 1);

    // แบบฝึก: ลองลบ `mut` ออกจาก count แล้วดู error ที่ compiler บอก
}
