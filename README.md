# rust-mechanics

สนามฝึกภาษา Rust สำหรับคนที่ถนัด JavaScript/TypeScript ทุกบทเรียนมีโค้ด JS เทียบให้ดูในคอมเมนต์

## เริ่มต้น

```bash
# ติดตั้ง Rust (ถ้ายังไม่มี)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# รันบทเรียน
cargo run --example 01_variables
```

## บทเรียน

| # | ไฟล์ | หัวข้อ | เทียบกับ JS |
|---|------|--------|-------------|
| 1 | `examples/01_variables.rs` | ตัวแปร, ชนิดข้อมูล, shadowing | `const` / `let` |
| 2 | `examples/02_ownership.rs` | Ownership, move, clone | (JS ใช้ GC) |
| 3 | `examples/03_borrowing.rs` | `&` และ `&mut` | การส่ง reference |
| 4 | `examples/04_structs.rs` | struct + impl | `class` |
| 5 | `examples/05_enums_match.rs` | enum + match | TS union type + `switch` |
| 6 | `examples/06_option_result.rs` | `Option`, `Result`, `?` | `undefined`, `??`, `try/catch` |
| 7 | `examples/07_collections.rs` | `Vec`, `HashMap`, `String` vs `&str` | `Array`, `Map` |
| 8 | `examples/08_iterators.rs` | iterator, closure | `map` / `filter` / `reduce` |
| 9 | `examples/09_traits.rs` | trait, generic, `dyn` | TS `interface` |

## ตารางเทียบเร็ว

| JavaScript | Rust |
|------------|------|
| `const x = 1` | `let x = 1` |
| `let x = 1` | `let mut x = 1` |
| `console.log(\`${x}\`)` | `println!("{x}")` |
| `undefined` / `null` | `Option<T>` → `None` |
| `throw` / `try/catch` | `Result<T, E>` + `?` |
| `arr.map(x => x * 2)` | `v.iter().map(\|x\| x * 2).collect()` |
| `npm` / `package.json` | `cargo` / `Cargo.toml` |
| `npm install lodash` | `cargo add serde` |
| `npm test` | `cargo test` |
| `prettier` / `eslint` | `cargo fmt` / `cargo clippy` |

## วิธีฝึก

1. อ่านคอมเมนต์ในไฟล์ แล้วรันดูผล
2. ลองเปิดบรรทัดที่มี `❌` เพื่อดู error ของ compiler — ข้อความ error ของ Rust อธิบายดีมาก อ่านให้จบ
3. แก้โค้ด เพิ่มบทเรียนใหม่เป็น `examples/10_xxx.rs` ได้เลย

## แหล่งเรียนต่อ

- [The Rust Book](https://doc.rust-lang.org/book/)
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/)
- [Rustlings](https://github.com/rust-lang/rustlings) — แบบฝึกหัดสั้นๆ
