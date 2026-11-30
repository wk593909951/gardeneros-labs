#![no_std]
#![no_main]

use user_lib::println;

const LIMIT: u32 = 100;

#[unsafe(no_mangle)]
extern "C" fn main() -> i32 {
    let sum: u32 = (1..=LIMIT).sum();
    println!("Sum 1..={} = {}", LIMIT, sum);
    assert_eq!(sum, LIMIT * (LIMIT + 1) / 2);
    println!("Test sum OK!");
    0
}
