mod context;

use core::arch::global_asm;
use riscv::register::{
    scause::{self, Exception, Interrupt, Trap},
    sie,
    stval,
    stvec::{self, TrapMode},
};

use crate::task::{exit_current_and_run_next, suspend_current_and_run_next};
use crate::timer::set_next_trigger;
use crate::syscall::syscall;

pub(crate) use context::TrapContext;

global_asm!(include_str!("trap.S"));

const _: () = {
    assert!(core::mem::size_of::<TrapContext>() == 34 * 8);
    assert!(core::mem::offset_of!(TrapContext, sstatus) == 32 * 8);
    assert!(core::mem::offset_of!(TrapContext, sepc) == 33 * 8);
};

pub fn enable_timer_interrupt() {
    unsafe { sie::set_stimer(); }
}

pub fn init() {
    unsafe extern "C" {
        fn __alltraps();
    }
    let entry = __alltraps as *const () as usize;
    unsafe { stvec::write(entry, TrapMode::Direct) };
    assert_eq!(stvec::read().bits(), entry);
    println!("[kernel] Trap vector (direct) at {:#x}", entry);
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn trap_handler(cx: *mut TrapContext) {
    let cause = scause::read().cause();
    let value = stval::read();
    match cause {
        Trap::Exception(Exception::UserEnvCall) => {
            let (id, args) = {
                let saved = unsafe { &mut *cx };
                saved.sepc += 4;
                (saved.x[17], [saved.x[10], saved.x[11], saved.x[12]])
            };
            let result = syscall(id, args);
            unsafe { (*cx).x[10] = result as usize };
        }
        Trap::Exception(Exception::StoreFault | Exception::StorePageFault) => {
            println!("[kernel] Store fault in application at {:#x}", value);
            exit_current_and_run_next();
        }
        Trap::Exception(Exception::IllegalInstruction) => {
            println!("[kernel] Illegal instruction in application");
            exit_current_and_run_next();
        }
        Trap::Interrupt(Interrupt::SupervisorTimer) => {
            set_next_trigger();
            suspend_current_and_run_next();
        }
        _ => panic!("Unsupported trap {:?}, stval = {:#x}!", cause, value),
    }
}
