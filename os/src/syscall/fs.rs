use alloc::vec::Vec;
use crate::mm::translated_byte_buffer;
use crate::task::current_user_token;

const FD_STDOUT: usize = 1;

pub fn sys_write(fd: usize, buf: *const u8, len: usize) -> isize {
    if fd != FD_STDOUT {
        return -1;
    }
    if len == 0 {
        return 0;
    }

    let Some(buffers) = translated_byte_buffer(current_user_token(), buf, len) else {
        return -1;
    };
    let mut bytes = Vec::with_capacity(len);
    for buffer in buffers {
        bytes.extend_from_slice(buffer);
    }
    let Ok(text) = core::str::from_utf8(&bytes) else {
        return -1;
    };
    print!("{}", text);
    len as isize
}
