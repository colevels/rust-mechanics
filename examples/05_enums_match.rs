// บทที่ 5: Enum + match — เหมือน union type ใน TypeScript แต่เก่งกว่า
// รัน: cargo run --example 05_enums_match
//
// TS:
//   type Shape =
//     | { kind: "circle"; r: number }
//     | { kind: "rect"; w: number; h: number };

enum Shape {
    Circle { r: f64 },
    Rect { w: f64, h: f64 },
    Point,
}

fn area(shape: &Shape) -> f64 {
    // match ต้องครอบคลุมทุกกรณี ไม่งั้น compile ไม่ผ่าน
    // (ลองลบแขน Point ออกดู)
    match shape {
        Shape::Circle { r } => std::f64::consts::PI * r * r,
        Shape::Rect { w, h } => w * h,
        Shape::Point => 0.0,
    }
}

fn main() {
    let shapes = vec![
        Shape::Circle { r: 1.0 },
        Shape::Rect { w: 2.0, h: 3.0 },
        Shape::Point,
    ];
    for s in &shapes {
        println!("area = {:.2}", area(s));
    }

    // match กับตัวเลขก็ได้ ทรงพลังกว่า switch
    for n in [0, 3, 15, 100] {
        let label = match n {
            0 => "zero",
            1..=9 => "single digit",
            x if x % 5 == 0 => "multiple of 5",
            _ => "other", // _ = default
        };
        println!("{n}: {label}");
    }
}
