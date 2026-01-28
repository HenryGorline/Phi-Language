use std::alloc::Layout;
use std::ptr::NonNull;

#[derive(Debug,Clone)]
pub struct Block {
    pub ptr: NonNull<u8>,
    pub layout: Layout,
}
impl Block {
    pub fn new(ptr: NonNull<u8>, layout: Layout) -> Block {
        Block { ptr, layout }
    }
}