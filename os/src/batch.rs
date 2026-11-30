use core::arch::asm;
use core::cell::{RefCell, UnsafeCell};
use core::mem::size_of;

use crate::trap::TrapContext;

use lazy_static::lazy_static;

const MAX_APP_NUM: usize = 16;
const APP_BASE_ADDRESS: usize = 0x8040_0000;
const APP_SIZE_LIMIT: usize = 0x2_0000;

struct AppManager {
    inner: RefCell<AppManagerInner>,
}

struct AppManagerInner {
    num_app: usize,
    current_app: usize,
    app_start: [usize; MAX_APP_NUM + 1],
}

// This lab uses one hart. Batch operations keep interrupts disabled.
unsafe impl Sync for AppManager {}

impl AppManagerInner {
    fn print_app_info(&self) {
        println!("[kernel] num_app = {}", self.num_app);
        for index in 0..self.num_app {
            println!(
                "[kernel] app_{} [{:#x}, {:#x})",
                index, self.app_start[index], self.app_start[index + 1],
            );
        }
    }

    fn load_app(&self, app_id: usize) {
        assert!(app_id < self.num_app, "All applications completed!");
        let start = self.app_start[app_id];
        let end = self.app_start[app_id + 1];
        assert!(end > start && end - start <= APP_SIZE_LIMIT, "invalid app image size");
        let size = end - start;
        let destination = APP_BASE_ADDRESS as *mut u8;

        unsafe {
            for offset in 0..APP_SIZE_LIMIT {
                destination.add(offset).write_volatile(0);
            }
            core::ptr::copy_nonoverlapping(start as *const u8, destination, size);
            asm!("fence.i", options(nostack));
        }

        println!("[kernel] Loaded app_{} ({} bytes) at {:#x}", app_id, size, APP_BASE_ADDRESS);
    }
}

lazy_static! {
    static ref APP_MANAGER: AppManager = AppManager {
        inner: RefCell::new({
            unsafe extern "C" {
                static _num_app: usize;
            }

            let table = &raw const _num_app;
            let num_app = unsafe { table.read_volatile() };
            assert!((1..=MAX_APP_NUM).contains(&num_app), "invalid application count");

            let addresses = unsafe { core::slice::from_raw_parts(table.add(1), num_app + 1) };
            let mut app_start = [0; MAX_APP_NUM + 1];
            app_start[..=num_app].copy_from_slice(addresses);

            AppManagerInner { num_app, current_app: 0, app_start }
        }),
    };
}

pub fn init() {
    APP_MANAGER.inner.borrow().print_app_info();
}

pub fn load_next_app() {
    let mut manager = APP_MANAGER.inner.borrow_mut();
    manager.load_app(manager.current_app);
    manager.current_app += 1;
}

const STACK_SIZE: usize = 4096 * 2;

#[repr(align(4096))]
struct Stack(UnsafeCell<[u8; STACK_SIZE]>);

// Separate writable stacks for the single-hart batch kernel.
unsafe impl Sync for Stack {}

impl Stack {
    const fn new() -> Self {
        Self(UnsafeCell::new([0; STACK_SIZE]))
    }

    fn bottom(&self) -> usize {
        self.0.get() as *mut u8 as usize
    }

    fn get_sp(&self) -> usize {
        self.bottom() + STACK_SIZE
    }
}

static KERNEL_STACK: Stack = Stack::new();
static USER_STACK: Stack = Stack::new();

unsafe fn push_kernel_context(context: TrapContext) -> *mut TrapContext {
    let slot = (KERNEL_STACK.get_sp() - size_of::<TrapContext>()) as *mut TrapContext;
    unsafe { slot.write(context) };
    slot
}

pub fn verify_stack_layout() {
    let kernel_sp = KERNEL_STACK.get_sp();
    let user_sp = USER_STACK.get_sp();
    assert!(kernel_sp <= USER_STACK.bottom() || user_sp <= KERNEL_STACK.bottom());

    let mut context = TrapContext {
        x: [0; 32],
        sstatus: 0,
        sepc: APP_BASE_ADDRESS,
    };
    context.x[2] = user_sp;
    let slot = unsafe { push_kernel_context(context) };
    let saved = unsafe { slot.read_volatile() };
    assert_eq!(saved.x[2], user_sp);
    assert_eq!(saved.sstatus, 0);
    assert_eq!(saved.sepc, APP_BASE_ADDRESS);
    assert_eq!(slot as usize % 16, 0);

    println!("[kernel] kernel stack [{:#x}, {:#x}), {} bytes", KERNEL_STACK.bottom(), kernel_sp, STACK_SIZE);
    println!("[kernel] user stack [{:#x}, {:#x}), {} bytes", USER_STACK.bottom(), user_sp, STACK_SIZE);
    println!(
        "[kernel] TrapContext at {:#x}, {} bytes, user sp={:#x}, sepc={:#x}",
        slot as usize, size_of::<TrapContext>(), saved.x[2], saved.sepc,
    );
}

pub(crate) fn user_buffer_is_valid(start: usize, len: usize) -> bool {
    let Some(end) = start.checked_add(len) else {
        return false;
    };
    (start >= APP_BASE_ADDRESS && end <= APP_BASE_ADDRESS + APP_SIZE_LIMIT)
        || (start >= USER_STACK.bottom() && end <= USER_STACK.get_sp())
}

pub fn run_next_app() -> ! {
    load_next_app();
    let user_sp = USER_STACK.get_sp();
    let context = TrapContext::app_init_context(APP_BASE_ADDRESS, user_sp);
    let slot = unsafe { push_kernel_context(context) };

    println!("[kernel] Entering user mode at {:#x}, user sp={:#x}", APP_BASE_ADDRESS, user_sp);

    unsafe extern "C" {
        fn __restore(context: *const TrapContext) -> !;
    }
    unsafe { __restore(slot) }
}
