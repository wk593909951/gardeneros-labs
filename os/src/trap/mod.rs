mod context;

use core::arch::{asm, global_asm};
use core::sync::atomic::{AtomicBool, Ordering};
use riscv::register::{
    scause::{self, Exception, Interrupt, Trap},
    sie, stval, stvec::{self, TrapMode},
};
use crate::syscall::syscall;
use crate::task::{exit_current_and_run_next, suspend_current_and_run_next};
use crate::timer::set_next_trigger;
pub(crate) use context::TrapContext;

global_asm!(include_str!("trap.S"));

const _: () = {
    assert!(core::mem::size_of::<TrapContext>() == 37 * 8);
    assert!(core::mem::offset_of!(TrapContext, sstatus) == 32 * 8);
    assert!(core::mem::offset_of!(TrapContext, sepc) == 33 * 8);
    assert!(core::mem::offset_of!(TrapContext, kernel_satp) == 34 * 8);
    assert!(core::mem::offset_of!(TrapContext, kernel_sp) == 35 * 8);
    assert!(core::mem::offset_of!(TrapContext, trap_handler) == 36 * 8);
};

static FIRST_TIMER: AtomicBool = AtomicBool::new(true);

pub fn enable_timer_interrupt() {
    unsafe { sie::set_stimer(); }
}

use crate::task::{
    current_user_token,
    current_trap_cx,
};


use crate::config::{TRAP_CONTEXT, TRAMPOLINE};


pub fn init() {
    set_kernel_trap_entry();
}

fn set_kernel_trap_entry() {
    unsafe {
        stvec::write(trap_from_kernel as *const () as usize, TrapMode::Direct);
    }
}

fn set_user_trap_entry() {
    unsafe {
        stvec::write(TRAMPOLINE as *const () as usize, TrapMode::Direct);
    }
}

#[unsafe(no_mangle)]
pub fn trap_handler() -> ! {
    set_kernel_trap_entry();
    let scause = scause::read();
    let stval = stval::read();
    match scause.cause() {
        Trap::Exception(Exception::UserEnvCall) => {
            let (id, args) = {
                let cx = current_trap_cx();
                cx.sepc += 4;
                (cx.x[17], [cx.x[10], cx.x[11], cx.x[12]])
            };
            let result = syscall(id, args);
            current_trap_cx().x[10] = result as usize;
        }
        Trap::Exception(Exception::StoreFault) |
        Trap::Exception(Exception::StorePageFault) |
        Trap::Exception(Exception::InstructionFault) |
        Trap::Exception(Exception::InstructionPageFault) |
        Trap::Exception(Exception::LoadFault) |
        Trap::Exception(Exception::LoadPageFault) => {
            println!("[kernel] PageFault in application, bad addr = {:#x}, bad instruction = {:#x}, core dumped.", stval, current_trap_cx().sepc);
            exit_current_and_run_next(-2);
        }
        Trap::Exception(Exception::IllegalInstruction) => {
            println!("[kernel] IllegalInstruction in application, core dumped.");
            exit_current_and_run_next(-3);
        }
        Trap::Interrupt(Interrupt::SupervisorTimer) => {
            set_next_trigger();
            if FIRST_TIMER.swap(false, Ordering::Relaxed) {
                println!("[kernel] supervisor timer interrupt");
            }
            suspend_current_and_run_next();
        }
        _ => {
            panic!("Unsupported trap {:?}, stval = {:#x}!", scause.cause(), stval);
        }
    }
    trap_return();
}

#[unsafe(no_mangle)]
pub fn trap_return() -> ! {
    set_user_trap_entry();
    let trap_cx_ptr = TRAP_CONTEXT;
    let user_satp = current_user_token();
    unsafe extern "C" {
        fn __alltraps();
        fn __restore();
    }
    let restore_va = __restore as *const () as usize - __alltraps as *const () as usize + TRAMPOLINE;
    unsafe {
        asm!(
            "fence.i",
            "jr {restore_va}",
            restore_va = in(reg) restore_va,
            in("a0") trap_cx_ptr,
            in("a1") user_satp,
            options(noreturn)
        );
    }
}

#[unsafe(no_mangle)]
pub fn trap_from_kernel() -> ! {
    panic!("a trap from kernel!");
}
