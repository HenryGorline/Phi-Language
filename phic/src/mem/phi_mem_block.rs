use std::{alloc::Layout, ptr::NonNull};

#[derive(Clone, Debug)]
pub struct PhiMemBlock {
    pub ptr: NonNull<u8>,
    pub layout:Layout,
    pub ref_count: usize
}
impl PhiMemBlock {
    pub fn new(ptr: NonNull<u8>, layout: Layout) -> Self {
        PhiMemBlock {
            ptr,
            layout,
            ref_count: 1
        }
    }
    pub fn inc_ref(&mut self) {
        self.ref_count += 1;
    }
    pub fn dec_ref(&mut self) {
        self.ref_count -= 1;
    }
}