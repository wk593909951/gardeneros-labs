use crate::timer::get_time_ms;
use crate::task::{
    current_task_id, exit_current_and_run_next, suspend_current_and_run_next,
};

pub fn sys_exit(exit_code: i32) -> ! {
    println!("[kernel] app_{} exited with code {}", current_task_id(), exit_code);
    exit_current_and_run_next()
}

pub fn sys_yield() -> isize {
    suspend_current_and_run_next();
    0
}

pub fn sys_get_time() -> isize {
    get_time_ms() as isize
}

// process/lifecycle.rs contains the new process-control handlers. Link that
// module after named loading, PCB/scheduling and user-address translation land.
