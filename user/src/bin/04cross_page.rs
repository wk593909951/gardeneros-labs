#![no_std]
#![no_main]

use core::hint::black_box;
use user_lib::{println, write};

const PAGE_SIZE: usize = 4096;
const START: usize = PAGE_SIZE - 6;
const MESSAGE: &[u8] = b"cross-page: one write across two pages\n";

#[repr(align(4096))]
struct PageBuffer([u8; 2 * PAGE_SIZE]);

static BUFFER: PageBuffer = {
    let mut bytes = [0; 2 * PAGE_SIZE];
    let mut index = 0;
    while index < MESSAGE.len() {
        bytes[START + index] = MESSAGE[index];
        index += 1;
    }
    PageBuffer(bytes)
};

#[unsafe(no_mangle)]
extern "C" fn main() -> i32 {
    let bytes = &black_box(&BUFFER).0[START..START + MESSAGE.len()];
    let begin = bytes.as_ptr() as usize;
    let last = begin + bytes.len() - 1;
    let first_page_bytes = PAGE_SIZE - begin % PAGE_SIZE;
    if first_page_bytes != 6 || last / PAGE_SIZE != begin / PAGE_SIZE + 1 {
        println!("cross_page FAIL: unexpected buffer layout");
        return 1;
    }

    let written = write(1, bytes);
    println!(
        "cross_page: {:#x}..={:#x}, split={}+{}, write={}/{}",
        begin, last, first_page_bytes, bytes.len() - first_page_bytes, written, bytes.len()
    );
    if written != bytes.len() as isize {
        println!("cross_page FAIL: unexpected write length");
        return 2;
    }
    println!("Test cross_page OK!");
    0
}
