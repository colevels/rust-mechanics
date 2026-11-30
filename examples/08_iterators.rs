// บทที่ 8: Iterator — map/filter/reduce แบบที่คุ้นเคย
// รัน: cargo run --example 08_iterators
//
// JS:
//   const total = [1,2,3,4,5,6]
//     .filter(n => n % 2 === 0)
//     .map(n => n * n)
//     .reduce((a, b) => a + b, 0);

fn main() {
    let nums = vec![1, 2, 3, 4, 5, 6];

    // closure |n| ... = arrow function n => ...
    let total: i32 = nums.iter().filter(|n| *n % 2 == 0).map(|n| n * n).sum();
    println!("total = {total}");

    // ต้อง .collect() ถึงจะได้ Vec ออกมา (iterator เป็น lazy)
    let doubled: Vec<i32> = nums.iter().map(|n| n * 2).collect();
    println!("{doubled:?}");

    // reduce แบบมีค่าเริ่มต้น = fold
    let product = nums.iter().fold(1, |acc, n| acc * n);
    println!("product = {product}");

    // find / some / every
    println!("{:?}", nums.iter().find(|n| **n > 3)); // Some(4)
    println!("{}", nums.iter().any(|n| *n > 5)); // some
    println!("{}", nums.iter().all(|n| *n > 0)); // every

    // forEach พร้อม index = entries()
    for (i, n) in nums.iter().enumerate().take(3) {
        println!("[{i}] = {n}");
    }

    // join
    let words = ["rust", "is", "fun"];
    println!("{}", words.join(" "));
}
