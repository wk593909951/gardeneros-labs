use alloc::sync::Arc;

use crate::loader::get_app_data_by_name;
use crate::mm::{translated_refmut, translated_str};
use crate::task::{add_task, current_task, current_user_token};

const SYSCALL_GETPID: usize = 172;
const SYSCALL_FORK: usize = 220;
const SYSCALL_EXEC: usize = 221;
const SYSCALL_WAITPID: usize = 260;

pub(in crate::syscall) fn dispatch(id: usize, args: [usize; 3]) -> Option<isize> {
    match id {
        SYSCALL_GETPID => Some(sys_getpid()),
        SYSCALL_FORK => Some(sys_fork()),
        SYSCALL_EXEC => Some(sys_exec(args[0] as *const u8)),
        SYSCALL_WAITPID => Some(sys_waitpid(args[0] as isize, args[1] as *mut i32)),
        _ => None,
    }
}

fn sys_getpid() -> isize {
    current_task().unwrap().getpid() as isize
}

fn sys_fork() -> isize {
    let parent = current_task().unwrap();
    let child = parent.fork();
    let pid = child.getpid();
    child.inner_exclusive_access().get_trap_cx().x[10] = 0;
    add_task(child);
    pid as isize
}

fn sys_exec(path: *const u8) -> isize {
    let Some(path) = translated_str(current_user_token(), path) else {
        return -1;
    };
    let Some(data) = get_app_data_by_name(&path) else {
        return -1;
    };
    current_task().unwrap().exec(data);
    0
}

fn sys_waitpid(pid: isize, exit_code_ptr: *mut i32) -> isize {
    let task = current_task().unwrap();
    let mut inner = task.inner_exclusive_access();
    let matches = |child: &crate::task::TaskControlBlock| pid == -1 || pid == child.getpid() as isize;
    if !inner.children.iter().any(|child| matches(child)) {
        return -1;
    }
    let Some(index) = inner.children.iter().position(|child| {
        matches(child) && child.inner_exclusive_access().is_zombie()
    }) else {
        return -2;
    };
    let Some(exit_code) = translated_refmut(inner.memory_set.token(), exit_code_ptr) else {
        return -1;
    };

    let child = inner.children.remove(index);
    assert_eq!(Arc::strong_count(&child), 1);
    *exit_code = child.inner_exclusive_access().exit_code;
    child.getpid() as isize
}
