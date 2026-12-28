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
pub use processor::{run_tasks, current_task, current_trap_cx, current_user_token};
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

pub fn exit_current_and_run_next(exit_code: i32) -> ! {
    let task = take_current_task().unwrap();
    if Arc::ptr_eq(&task, &INITPROC) {
        crate::sbi::shutdown();
    }
    let mut inner = task.inner_exclusive_access();
    inner.task_status = TaskStatus::Zombie;
    inner.exit_code = exit_code;

    {
        let mut initproc_inner = INITPROC.inner_exclusive_access();
        for child in inner.children.drain(..) {
            child.inner_exclusive_access().parent = Some(Arc::downgrade(&INITPROC));
            initproc_inner.children.push(child);
        }
    }
    inner.memory_set.recycle_data_pages();
    drop(inner);
    drop(task);
    let mut unused = TaskContext::zero_init();
    schedule(&raw mut unused);
    panic!("exited task resumed");
}
