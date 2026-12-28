mod heap_allocator;
mod address;
mod frame_allocator;
mod page_table;
mod memory_set;

use address::{VPNRange, StepByOne};
pub use address::{PhysAddr, VirtAddr, PhysPageNum, VirtPageNum};
pub use frame_allocator::{FrameTracker, frame_alloc};
use page_table::{PTEFlags};
pub use page_table::{PageTable, PageTableEntry, translated_byte_buffer, translated_write_byte, translated_str, translated_refmut};
pub use memory_set::{MemorySet, KERNEL_SPACE, MapPermission, remap_test};

pub fn init() {
    heap_allocator::init_heap();
    frame_allocator::init_frame_allocator();
    KERNEL_SPACE.exclusive_access().activate();
}

pub fn translated_buffer_test() {
    let mut space = MemorySet::new_bare();
    space.insert_framed_area(
        0x1000.into(), 0x3000.into(), MapPermission::R | MapPermission::W | MapPermission::U,
    );
    let token = space.token();
    let pieces = translated_byte_buffer(token, 0x1ffe as *const u8, 4).unwrap();
    assert_eq!(pieces.iter().map(|p| p.len()).collect::<alloc::vec::Vec<_>>(), [2, 2]);
    assert!(translated_byte_buffer(token, 0x2ffe as *const u8, 4).is_none());
    assert!(translated_byte_buffer(token, usize::MAX as *const u8, 2).is_none());
    println!("translated_byte_buffer passed! split=2+2, unmapped and overflow rejected");
}
