use core::mem::size_of;

use super::{TaskContext, TaskManager, exit_current_and_run_next, suspend_current_and_run_next};
use crate::{loader, trap::TrapContext};

pub(super) fn prepare() -> TaskManager {
    {
        let applications = TaskManager::new(loader::get_num_app(), loader::init_app_cx);
        let inner = applications.inner.borrow();
        println!(
            "[task] {} user contexts prepared: TrapContext={} bytes, TaskContext={} bytes",
            applications.num_app, size_of::<TrapContext>(), size_of::<TaskContext>(),
        );
        for (id, task) in inner.tasks[..applications.num_app].iter().enumerate() {
            let task_sp = task.task_cx_ptr;
            let trap_sp = task_sp + size_of::<TaskContext>();
            let trap = unsafe { &*(trap_sp as *const TrapContext) };
            assert_eq!(task_sp % 16, 0);
            assert_eq!(trap_sp + size_of::<TrapContext>(), loader::kernel_stack_top(id));
            assert_eq!(trap.sepc, loader::get_base_i(id));
            assert_eq!(trap.x[2], loader::user_stack_top(id));
            assert_eq!(trap.sstatus & (1 << 8), 0);
            println!(
                "[task] app_{}: sepc={:#x}, user sp={:#x}, task sp={:#x}",
                id, trap.sepc, trap.x[2], task_sp,
            );
        }
    }

    // This stage uses the same scheduler to run two supervisor-mode check tasks.
    TaskManager::new(2, |id| {
        let entries = [first as extern "C" fn() -> !, second];
        let context = TaskContext::with_entry(entries[id] as *const () as usize);
        unsafe { context.push_onto(loader::kernel_stack_top(id)) }
    })
}

extern "C" fn first() -> ! {
    println!("[switch] task 0 entered");
    suspend_current_and_run_next();
    println!("[switch] task 0 resumed and exits");
    exit_current_and_run_next()
}

extern "C" fn second() -> ! {
    println!("[switch] task 1 entered");
    suspend_current_and_run_next();
    println!("[switch] task 1 resumed after task 0 exited");
    suspend_current_and_run_next();
    println!("[switch] task 1 continued as the only ready task");
    exit_current_and_run_next()
}
