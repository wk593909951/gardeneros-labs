use core::arch::asm;
use core::cell::RefCell;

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
