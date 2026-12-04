mod context;
mod switch;
mod task;

use core::cell::RefCell;

use crate::config::MAX_APP_NUM;
use crate::loader::{get_num_app, init_app_cx};
use lazy_static::lazy_static;

pub use context::TaskContext;
use switch::__switch;
use task::{TaskControlBlock, TaskStatus};

struct TaskManager {
    num_app: usize,
    inner: RefCell<TaskManagerInner>,
}

struct TaskManagerInner {
    tasks: [TaskControlBlock; MAX_APP_NUM],
    current_task: usize,
}

// This kernel schedules on one hart with interrupts disabled.
unsafe impl Sync for TaskManager {}

lazy_static! {
    static ref TASK_MANAGER: TaskManager = TaskManager::new();
}

impl TaskManager {
    fn new() -> Self {
        let num_app = get_num_app();
        assert!((1..=MAX_APP_NUM).contains(&num_app));
        let mut tasks = [
            TaskControlBlock { task_cx_ptr: 0, task_status: TaskStatus::UnInit };
            MAX_APP_NUM
        ];
        for (id, task) in tasks[..num_app].iter_mut().enumerate() {
            task.task_cx_ptr = init_app_cx(id);
            task.task_status = TaskStatus::Ready;
        }
        Self { num_app, inner: RefCell::new(TaskManagerInner { tasks, current_task: 0 }) }
    }

    fn run_first_task(&self) -> ! {
        let next_slot = {
            let mut inner = self.inner.borrow_mut();
            inner.tasks[0].task_status = TaskStatus::Running;
            &raw const inner.tasks[0].task_cx_ptr
        };
        let mut boot_context = 0;
        unsafe { __switch(&raw mut boot_context, next_slot) };
        panic!("The boot context must not be scheduled");
    }

    fn switch_after(&self, status: TaskStatus) {
        let mut inner = self.inner.borrow_mut();
        let current = inner.current_task;
        inner.tasks[current].task_status = status;

        let next = (1..=self.num_app)
            .map(|offset| (current + offset) % self.num_app)
            .find(|&id| inner.tasks[id].task_status == TaskStatus::Ready);
        let Some(next) = next else {
            drop(inner);
            println!("[kernel] All applications completed!");
            crate::sbi::shutdown();
        };

        inner.tasks[next].task_status = TaskStatus::Running;
        inner.current_task = next;
        if current == next {
            return;
        }

        let tasks = inner.tasks.as_mut_ptr();
        let current_slot = unsafe { &raw mut (*tasks.add(current)).task_cx_ptr };
        let next_slot = unsafe { &raw const (*tasks.add(next)).task_cx_ptr };
        drop(inner);
        unsafe { __switch(current_slot, next_slot) };
    }
}

pub fn run_first_task() -> ! {
    TASK_MANAGER.run_first_task()
}

pub fn suspend_current_and_run_next() {
    TASK_MANAGER.switch_after(TaskStatus::Ready);
}

pub fn exit_current_and_run_next() -> ! {
    TASK_MANAGER.switch_after(TaskStatus::Exited);
    panic!("An exited task must not be scheduled");
}

pub(crate) fn current_task_id() -> usize {
    TASK_MANAGER.inner.borrow().current_task
}
