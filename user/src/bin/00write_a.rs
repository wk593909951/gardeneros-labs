#![no_std]
#![no_main]

use user_lib::{print, println, yield_};

const WIDTH: usize = 10;
const HEIGHT: usize = 5;

#[unsafe(no_mangle)]
extern "C" fn main() -> i32 {
    for line in 1..=HEIGHT {
        for _ in 0..WIDTH {
            print!("A");
        }
        println!(" [{}/{}]", line, HEIGHT);
        yield_();
    }
    println!("Test write_a OK!");
    0
}
