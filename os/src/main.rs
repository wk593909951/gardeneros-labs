#![no_std]
#![no_main]
#![feature(alloc_error_handler)]

extern crate alloc;
#[macro_use]
extern crate bitflags;

#[macro_use]
mod console;
mod lang_items;
mod sbi;
mod syscall;
mod trap;
mod config;
mod loader;
mod task;
mod timer;
mod mm;
mod sync;

use core::arch::global_asm;

global_asm!(include_str!("entry.asm"));
global_asm!(include_str!("../link_app.S"));

fn clear_bss() {
    unsafe extern "C" {
        fn sbss();
        fn ebss();
    }
    let start = sbss as *const () as usize;
    let end = ebss as *const () as usize;
    (start..end).for_each(|address| unsafe { (address as *mut u8).write_volatile(0) });
}

#[unsafe(no_mangle)]
pub fn rust_main() -> ! {
    clear_bss();
    println!("[Kernel] Hello, world!");
    mm::init();
    let satp = riscv::register::satp::read().bits();
    assert_eq!(satp >> 60, 8);
    println!("[kernel] Sv39 active, satp={:#x}", satp);
    mm::remap_test();
    mm::translated_buffer_test();
    trap::init();
    trap::enable_timer_interrupt();
    timer::set_next_trigger();
    task::run_first_task()
}
