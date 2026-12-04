use crate::{loader::user_buffer_is_valid, task::current_task_id};

const FD_STDOUT: usize = 1;

pub fn sys_write(fd: usize, address: usize, len: usize) -> isize {
    if fd != FD_STDOUT {
        return -1;
    }
    if len == 0 {
        return 0;
    }
    if !user_buffer_is_valid(current_task_id(), address, len) {
        return -1;
    }

    let bytes = unsafe { core::slice::from_raw_parts(address as *const u8, len) };
    let Ok(text) = core::str::from_utf8(bytes) else {
        return -1;
    };
    print!("{}", text);
    len as isize
}
