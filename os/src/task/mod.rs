mod context;
mod manager;
mod pid;
mod processor;
mod switch;
mod task;

use alloc::sync::Arc;
use lazy_static::lazy_static;
use processor::{schedule, take_current_task};
use switch::__switch;

pub use context::TaskContext;
pub use processor::{current_task, current_trap_cx, current_user_token};
pub use task::{TaskControlBlock, TaskStatus};

use crate::loader::get_app_data_by_name;
pub(crate) use manager::add_task;

lazy_static! {
    pub static ref INITPROC: Arc<TaskControlBlock> = Arc::new(
        TaskControlBlock::new(get_app_data_by_name("initproc").unwrap())
    );
}

pub fn add_initproc() {
    add_task(INITPROC.clone());
}

pub fn run_first_task() -> ! {
    add_initproc();
    println!("[kernel] initproc queued, pid={}", INITPROC.getpid());
    crate::sbi::shutdown()
}

pub fn current_task_id() -> usize {
    current_task().unwrap().getpid()
}

pub fn suspend_current_and_run_next() {
    // There must be an application running.
    let task = take_current_task().unwrap();

    // ---- access current TCB exclusively
    let mut task_inner = task.inner_exclusive_access();
    let task_cx_ptr = &mut task_inner.task_cx as *mut TaskContext;
    // Change status to Ready
    task_inner.task_status = TaskStatus::Ready;
    drop(task_inner);
    // ---- release current PCB

    // push back to ready queue.
    add_task(task);
    // jump to scheduling cycle
    schedule(task_cx_ptr);
}

pub fn exit_current_and_run_next() -> ! {
    let task = take_current_task().unwrap();
    task.inner_exclusive_access().task_status = TaskStatus::Zombie;
    let mut unused = TaskContext::zero_init();
    schedule(&raw mut unused);
    panic!("exited task resumed");
}
