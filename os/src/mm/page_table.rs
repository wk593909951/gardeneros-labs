use bitflags::*;

bitflags! {
    pub struct PTEFlags: u8 {
        const V = 1 << 0;
        const R = 1 << 1;
        const W = 1 << 2;
        const X = 1 << 3;
        const U = 1 << 4;
        const G = 1 << 5;
        const A = 1 << 6;
        const D = 1 << 7;
    }
}

use super::{frame_alloc, PhysAddr, PhysPageNum, FrameTracker, VirtPageNum, VirtAddr, StepByOne};

#[derive(Copy, Clone)]
#[repr(C)]
pub struct PageTableEntry {
    pub bits: usize,
}

impl PageTableEntry {
    pub fn new(ppn: PhysPageNum, flags: PTEFlags) -> Self {
        PageTableEntry {
            bits: ppn.0 << 10 | flags.bits as usize,
        }
    }
    pub fn empty() -> Self {
        PageTableEntry {
            bits: 0,
        }
    }
    pub fn ppn(&self) -> PhysPageNum {
        (self.bits >> 10 & ((1usize << 44) - 1)).into()
    }
    pub fn flags(&self) -> PTEFlags {
        PTEFlags::from_bits(self.bits as u8).unwrap()
    }
    pub fn is_valid(&self) -> bool {
        (self.flags() & PTEFlags::V) != PTEFlags::empty()
    }
    pub fn readable(&self) -> bool {
        (self.flags() & PTEFlags::R) != PTEFlags::empty()
    }
    pub fn writable(&self) -> bool {
        (self.flags() & PTEFlags::W) != PTEFlags::empty()
    }
    pub fn executable(&self) -> bool {
        (self.flags() & PTEFlags::X) != PTEFlags::empty()
    }
}

use alloc::vec::Vec;
use alloc::vec;

pub struct PageTable {
    root_ppn: PhysPageNum,
    frames: Vec<FrameTracker>,
}

impl PageTable {
    pub fn new() -> Self {
        let frame = frame_alloc().unwrap();
        PageTable {
            root_ppn: frame.ppn,
            frames: vec![frame],
        }
    }
}

impl PageTable {
    fn find_pte_create(&mut self, vpn: VirtPageNum) -> Option<&mut PageTableEntry> {
        let idxs = vpn.indexes();
        let mut ppn = self.root_ppn;
        let mut result: Option<&mut PageTableEntry> = None;
        for i in 0..3 {
            let pte = &mut ppn.get_pte_array()[idxs[i]];
            if i == 2 {
                result = Some(pte);
                break;
            }
            if !pte.is_valid() {
                let frame = frame_alloc().unwrap();
                *pte = PageTableEntry::new(frame.ppn, PTEFlags::V);
                self.frames.push(frame);
            }
            ppn = pte.ppn();
        }
        result
    }

    #[allow(unused)]
    pub fn map(&mut self, vpn: VirtPageNum, ppn: PhysPageNum, flags: PTEFlags) {
        let pte = self.find_pte_create(vpn).unwrap();
        assert!(!pte.is_valid(), "vpn {:?} is mapped before mapping", vpn);
        *pte = PageTableEntry::new(ppn, flags | PTEFlags::V);
    }

    #[allow(unused)]
    pub fn unmap(&mut self, vpn: VirtPageNum) {
        let pte = self.find_pte_create(vpn).unwrap();
        assert!(pte.is_valid(), "vpn {:?} is invalid before unmapping", vpn);
        *pte = PageTableEntry::empty();
    }
}

impl PageTable {
    /// Temporarily used to get arguments from user space.
    pub fn from_token(satp: usize) -> Self {
        Self {
            root_ppn: PhysPageNum::from(satp & ((1usize << 44) - 1)),
            frames: Vec::new(),
        }
    }

    fn find_pte(&self, vpn: VirtPageNum) -> Option<&PageTableEntry> {
        let idxs = vpn.indexes();
        let mut ppn = self.root_ppn;
        let mut result: Option<&PageTableEntry> = None;
        for i in 0..3 {
            let pte = &ppn.get_pte_array()[idxs[i]];
            if i == 2 {
                result = Some(pte);
                break;
            }
            if !pte.is_valid() {
                return None;
            }
            ppn = pte.ppn();
        }
        result
    }

    pub fn translate(&self, vpn: VirtPageNum) -> Option<PageTableEntry> {
        self.find_pte(vpn)
            .map(|pte| {pte.clone()})
    }
    pub fn token(&self) -> usize {
        8usize << 60 | self.root_ppn.0
    }
}

// Auxiliary check for lab 6, step 5. This table is never activated.
pub(super) fn page_table_test() {
    let mut pt = PageTable::new();
    let vpn = VirtAddr::from(0x4040_3000).floor();
    let mut next = vpn;
    next.step();
    assert_eq!(vpn.indexes(), [1, 2, 3]);
    assert!(pt.translate(vpn).is_none());
    assert_eq!(pt.frames.len(), 1);
    println!("before map: {:?}, indexes={:?}, table frames={}", vpn, vpn.indexes(), pt.frames.len());

    let a = frame_alloc().unwrap();
    let b = frame_alloc().unwrap();
    pt.map(vpn, a.ppn, PTEFlags::R | PTEFlags::W);
    assert_eq!(pt.frames.len(), 3);
    let first = pt.translate(vpn).unwrap();
    assert_eq!(first.ppn(), a.ppn);
    assert_eq!(first.flags(), PTEFlags::V | PTEFlags::R | PTEFlags::W);
    println!("map: {:?} -> {:?}, flags={:#x}, table frames={}", vpn, first.ppn(), first.flags().bits(), pt.frames.len());

    pt.map(next, b.ppn, PTEFlags::R);
    assert_eq!(pt.frames.len(), 3);
    let token = pt.token();
    assert_eq!(token >> 60, 8);
    let view = PageTable::from_token(token);
    assert_eq!(view.root_ppn, pt.root_ppn);
    assert_eq!(view.translate(vpn).unwrap().bits, first.bits);
    let second = view.translate(next).unwrap();
    assert_eq!(second.ppn(), b.ppn);
    assert_eq!(second.flags(), PTEFlags::V | PTEFlags::R);
    println!("token={:#x}, {:?} -> {:?}, flags={:#x}, table frames={}", token, next, second.ppn(), second.flags().bits(), pt.frames.len());

    pt.unmap(vpn);
    let cleared = view.translate(vpn).unwrap();
    assert_eq!(cleared.bits, 0);
    assert_eq!(view.translate(next).unwrap().bits, second.bits);
    println!("unmap: {:?} valid={}, neighbor still valid", vpn, cleared.is_valid());
    pt.unmap(next);
    assert!(!view.translate(next).unwrap().is_valid());
    println!("page_table_test passed!");
}

pub fn translated_byte_buffer(token: usize, ptr: *const u8, len: usize) -> Option<Vec<&'static [u8]>> {
    let page_table = PageTable::from_token(token);
    let mut start = ptr as usize;
    let end = start.checked_add(len)?;
    if start >= (1usize << 38) || end > (1usize << 38) {
        return None;
    }
    let mut v = Vec::new();
    while start < end {
        let start_va = VirtAddr::from(start);
        let mut vpn = start_va.floor();
        let pte = page_table.translate(vpn)?;
        if !pte.flags().contains(PTEFlags::V | PTEFlags::U | PTEFlags::R) {
            return None;
        }
        let ppn = pte.ppn();
        vpn.step();
        let mut end_va: VirtAddr = vpn.into();
        end_va = end_va.min(VirtAddr::from(end));
        if end_va.page_offset() == 0 {
            v.push(&ppn.get_bytes_array()[start_va.page_offset()..]);
        } else {
            v.push(&ppn.get_bytes_array()[start_va.page_offset()..end_va.page_offset()]);
        }
        start = end_va.into();
    }
    Some(v)
}

pub fn translated_write_byte(token: usize, ptr: *mut u8) -> Option<*mut u8> {
    let addr = ptr as usize;
    if addr >= (1usize << 38) {
        return None;
    }
    let va = VirtAddr::from(addr);
    let entry = PageTable::from_token(token).translate(va.floor())?;
    if !entry.flags().contains(PTEFlags::V | PTEFlags::U | PTEFlags::W) {
        return None;
    }
    let page_base = PhysAddr::from(entry.ppn()).0;
    Some((page_base + va.page_offset()) as *mut u8)
}

use alloc::string::String;

impl PageTable {
    pub fn translate_va(&self, va: VirtAddr, access: PTEFlags) -> Option<PhysAddr> {
        if va.0 >= (1usize << 38) {
            return None;
        }
        let entry = self.translate(va.floor())?;
        if !entry.flags().contains(PTEFlags::V | PTEFlags::U | access) {
            return None;
        }
        let base = PhysAddr::from(entry.ppn());
        Some(PhysAddr::from(base.0 + va.page_offset()))
    }
}

pub fn translated_str(token: usize, ptr: *const u8) -> Option<String> {
    let table = PageTable::from_token(token);
    let mut addr = ptr as usize;
    let mut path = String::new();
    loop {
        let pa = table.translate_va(VirtAddr::from(addr), PTEFlags::R)?;
        let byte = unsafe { (pa.0 as *const u8).read() };
        if byte == 0 {
            return Some(path);
        }
        path.push(byte as char);
        addr += 1;
    }
}

pub fn translated_refmut<T>(token: usize, ptr: *mut T) -> Option<&'static mut T> {
    let va = VirtAddr::from(ptr as usize);
    if !ptr.is_aligned() || va.page_offset() + core::mem::size_of::<T>() > crate::config::PAGE_SIZE {
        return None;
    }
    let pa = PageTable::from_token(token).translate_va(va, PTEFlags::W)?;
    Some(pa.get_mut())
}
