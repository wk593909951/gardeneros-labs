use core::mem::{offset_of, size_of};

#[repr(C, align(16))]
pub struct TaskContext {
    ra: usize,
    s: [usize; 12],
}

const _: () = {
    assert!(offset_of!(TaskContext, ra) == 0);
    assert!(offset_of!(TaskContext, s) == 8);
    assert!(size_of::<TaskContext>() == 112);
};

impl TaskContext {
    pub fn goto_restore() -> Self {
        unsafe extern "C" {
            fn __restore();
        }
        Self { ra: __restore as *const () as usize, s: [0; 12] }
    }

    /// The caller provides an aligned top of an unused kernel stack region.
    pub(crate) unsafe fn push_onto(self, stack_top: usize) -> usize {
        let sp = stack_top - size_of::<Self>();
        unsafe { (sp as *mut Self).write(self) };
        sp
    }
}
