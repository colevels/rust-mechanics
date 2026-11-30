// บทที่ 6: Option และ Result — ลาก่อน null/undefined และ try/catch
// รัน: cargo run --example 06_option_result
//
// JS:
//   const user = users.find(u => u.id === 2);   // อาจเป็น undefined
//   const n = parseInt("abc");                    // NaN เงียบๆ
//   user?.name ?? "anonymous"

fn find_name(id: u32) -> Option<&'static str> {
    match id {
        1 => Some("Ada"),
        2 => Some("Linus"),
        _ => None, // แทน undefined
    }
}

fn parse_age(s: &str) -> Result<u32, String> {
    s.trim()
        .parse::<u32>()
        .map_err(|e| format!("'{s}' ไม่ใช่อายุ: {e}"))
}

// ? = ถ้า Err ให้ return ออกไปเลย (คล้าย throw อัตโนมัติ)
fn next_year_age(s: &str) -> Result<u32, String> {
    let age = parse_age(s)?;
    Ok(age + 1)
}

fn main() {
    // ?? ใน JS = unwrap_or
    println!("{}", find_name(1).unwrap_or("anonymous"));
    println!("{}", find_name(9).unwrap_or("anonymous"));

    // if let = จับเฉพาะกรณีที่มีค่า
    if let Some(name) = find_name(2) {
        println!("found {name}");
    }

    // Result ต้องจัดการเสมอ — ไม่มี error ที่หลุดไปเงียบๆ
    for input in ["30", "abc"] {
        match next_year_age(input) {
            Ok(age) => println!("ปีหน้าอายุ {age}"),
            Err(e) => println!("error: {e}"),
        }
    }

    // .unwrap() = "มั่นใจว่ามีค่าแน่" ถ้าไม่มีจะ panic (crash) — ใช้ตอนทดลองเท่านั้น
}
