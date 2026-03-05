use std::{alloc::Layout};
use indexmap::IndexMap;

#[derive(Clone, Debug, PartialEq)]
pub struct PhiCHeap {
    pub blocks: IndexMap<*mut u8,Layout>
}
impl PhiCHeap {
    pub fn new() -> Self {
        PhiCHeap {
            blocks: IndexMap::new()
        }
    }
    pub fn alloc(&mut self, size: usize) -> *mut u8 {
        let layout = Layout::from_size_align(size, 1).unwrap();
        let ptr = unsafe { std::alloc::alloc(layout) };
        self.blocks.insert(ptr, layout);
        ptr
    }
    pub fn dealloc(&mut self, ptr: *mut u8) {
        let block = self.blocks.remove(&ptr);
        if let Some(block) = block {
            unsafe { std::alloc::dealloc(ptr, block) };
        } 
    }
}
