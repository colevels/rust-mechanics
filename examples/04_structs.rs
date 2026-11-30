// บทที่ 4: Struct + impl — แทน object/class
// รัน: cargo run --example 04_structs
//
// JS:
//   class User {
//     constructor(name, age) { this.name = name; this.age = age; }
//     greet() { return `Hi, I'm ${this.name}`; }
//     birthday() { this.age += 1; }
//   }

#[derive(Debug, Clone)] // ให้ print ด้วย {:?} และ .clone() ได้
struct User {
    name: String,
    age: u32,
}

impl User {
    // ไม่มี constructor — นิยมเขียนฟังก์ชันชื่อ new
    fn new(name: &str, age: u32) -> Self {
        Self {
            name: name.to_string(),
            age,
        }
    }

    // &self = อ่านอย่างเดียว
    fn greet(&self) -> String {
        format!("Hi, I'm {}", self.name)
    }

    // &mut self = แก้ไขตัวเอง
    fn birthday(&mut self) {
        self.age += 1;
    }
}

fn main() {
    let mut user = User::new("Ada", 36);
    println!("{}", user.greet());
    user.birthday();
    println!("{user:?}");
    println!("{user:#?}"); // pretty print เหมือน JSON.stringify(x, null, 2)

    // spread แบบ { ...user, name: "Bob" }
    let bob = User {
        name: "Bob".into(),
        ..user.clone()
    };
    println!("{bob:?}");
}
