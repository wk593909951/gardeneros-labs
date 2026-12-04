use core::arch::asm;
use core::cell::UnsafeCell;
use core::slice;

use crate::config::{
    APP_BASE_ADDRESS, APP_SIZE_LIMIT, KERNEL_STACK_SIZE, MAX_APP_NUM, USER_STACK_SIZE,
};

#[repr(align(4096))]
struct Stack<const SIZE: usize>(UnsafeCell<[u8; SIZE]>);

// The course kernel runs on one hart and assigns each stack to one task.
unsafe impl<const SIZE: usize> Sync for Stack<SIZE> {}

impl<const SIZE: usize> Stack<SIZE> {
    const fn new() -> Self {
        Self(UnsafeCell::new([0; SIZE]))
    }

    fn top(&self) -> usize {
        self.0.get() as usize + SIZE
    }
}

static KERNEL_STACKS: [Stack<KERNEL_STACK_SIZE>; MAX_APP_NUM] =
    [const { Stack::new() }; MAX_APP_NUM];
static USER_STACKS: [Stack<USER_STACK_SIZE>; MAX_APP_NUM] =
    [const { Stack::new() }; MAX_APP_NUM];

unsafe extern "C" {
    static _num_app: usize;
}

pub fn get_base_i(app_id: usize) -> usize {
    APP_BASE_ADDRESS + app_id * APP_SIZE_LIMIT
}

pub fn get_num_app() -> usize {
    let count = unsafe { (&raw const _num_app).read_volatile() };
    assert!((1..=MAX_APP_NUM).contains(&count), "invalid application count");
    count
}

pub fn kernel_stack_top(app_id: usize) -> usize {
    KERNEL_STACKS[app_id].top()
}

pub fn user_stack_top(app_id: usize) -> usize {
    USER_STACKS[app_id].top()
}

pub fn load_apps() {
    let count = get_num_app();
    println!("[loader] num_app = {}", count);
    let addresses = unsafe { slice::from_raw_parts((&raw const _num_app).add(1), count + 1) };

    for (id, bounds) in addresses.windows(2).enumerate() {
        let size = bounds[1].checked_sub(bounds[0]).expect("invalid image bounds");
        assert!((1..=APP_SIZE_LIMIT).contains(&size), "invalid image size");

        let address = get_base_i(id);
        let source = unsafe { slice::from_raw_parts(bounds[0] as *const u8, size) };
        let slot = unsafe { slice::from_raw_parts_mut(address as *mut u8, APP_SIZE_LIMIT) };

        slot.fill(0);
        slot[..size].copy_from_slice(source);
        println!("[loader] app_{}: {} bytes -> {:#x}", id, size, address);
    }

    unsafe { asm!("fence.i", options(nostack)) };
}

pub(crate) fn init_app_cx(app_id: usize) -> usize {
    use crate::{task::TaskContext, trap::TrapContext};
    use core::mem::size_of;

    let trap_sp = kernel_stack_top(app_id) - size_of::<TrapContext>();
    let trap = TrapContext::app_init_context(get_base_i(app_id), user_stack_top(app_id));
    unsafe {
        (trap_sp as *mut TrapContext).write(trap);
        TaskContext::goto_restore().push_onto(trap_sp)
    }
}

pub(crate) fn user_buffer_is_valid(app_id: usize, start: usize, len: usize) -> bool {
    let Some(end) = start.checked_add(len) else {
        return false;
    };
    let base = get_base_i(app_id);
    let stack_top = user_stack_top(app_id);
    (start >= base && end <= base + APP_SIZE_LIMIT)
        || (start >= stack_top - USER_STACK_SIZE && end <= stack_top)
}
