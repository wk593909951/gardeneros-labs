use alloc::vec::Vec;
use crate::mm::{translated_byte_buffer, translated_write_byte};
use crate::sbi::console_getchar;
use crate::task::{current_user_token, suspend_current_and_run_next};

const FD_STDIN: usize = 0;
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

pub fn sys_read(fd: usize, buf: *mut u8, len: usize) -> isize {
    if fd != FD_STDIN || len != 1 {
        return -1;
    }
    let Some(destination) = translated_write_byte(current_user_token(), buf) else {
        return -1;
    };

    loop {
        let value = console_getchar();
        // OpenSBI reports an empty console as -1. The text shell ignores NUL.
        if (1..=255).contains(&value) {
            // The current process owns this mapping throughout the syscall.
            unsafe { destination.write_volatile(value as u8) };
            return 1;
        }
        suspend_current_and_run_next();
    }
}
