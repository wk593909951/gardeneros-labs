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
use manager::add_task;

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
    let task = current_task().unwrap();
    let task_cx_ptr = {
        let mut inner = task.inner_exclusive_access();
        inner.task_status = TaskStatus::Ready;
        &raw mut inner.task_cx
    };
    drop(task);
    add_task(take_current_task().unwrap());
    schedule(task_cx_ptr);
}

pub fn exit_current_and_run_next() -> ! {
    let task = take_current_task().unwrap();
    task.inner_exclusive_access().task_status = TaskStatus::Zombie;
    let mut unused = TaskContext::zero_init();
    schedule(&raw mut unused);
    panic!("exited task resumed");
}
