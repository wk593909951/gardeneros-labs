#![no_std]
#![no_main]

#[macro_use]
mod console;
mod lang_items;
mod sbi;
mod syscall;
mod trap;
mod batch;
mod config;
mod loader;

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
    trap::init();
    batch::init();

    let num_app = loader::load_apps();
    for id in 0..num_app {
        let kernel_top = loader::kernel_stack_top(id);
        let user_top = loader::user_stack_top(id);
        println!(
            "[loader] app_{} stacks: kernel [{:#x}, {:#x}), user [{:#x}, {:#x})",
            id,
            kernel_top - config::KERNEL_STACK_SIZE,
            kernel_top,
            user_top - config::USER_STACK_SIZE,
            user_top,
        );
    }
    println!("[loader] All {} application images loaded.", num_app);
    sbi::shutdown();
}
