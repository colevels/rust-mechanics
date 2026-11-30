// บทที่ 9: Trait — คล้าย interface ใน TypeScript
// รัน: cargo run --example 09_traits
//
// TS:
//   interface Speak { speak(): string }
//   class Dog implements Speak { speak() { return "Woof" } }

trait Speak {
    fn speak(&self) -> String;

    // trait มี default method ได้
    fn speak_twice(&self) -> String {
        format!("{} {}", self.speak(), self.speak())
    }
}

struct Dog;
struct Cat {
    name: String,
}

impl Speak for Dog {
    fn speak(&self) -> String {
        "Woof".into()
    }
}

impl Speak for Cat {
    fn speak(&self) -> String {
        format!("{} says meow", self.name)
    }
}

// generic: รับอะไรก็ได้ที่ implement Speak
fn introduce(x: &impl Speak) {
    println!("{}", x.speak_twice());
}

fn main() {
    introduce(&Dog);
    introduce(&Cat { name: "Tom".into() });

    // เก็บหลายชนิดใน Vec เดียว ต้องใช้ Box<dyn Trait>
    let animals: Vec<Box<dyn Speak>> = vec![
        Box::new(Dog),
        Box::new(Cat {
            name: "Kitty".into(),
        }),
    ];
    for a in &animals {
        println!("{}", a.speak());
    }
}
