mod heap_allocator;
mod address;
mod page_table;

pub use address::PhysPageNum;
use page_table::{PTEFlags};
pub use page_table::{PageTableEntry};

pub fn init() {
    heap_allocator::init_heap();
    heap_allocator::heap_test();
}
