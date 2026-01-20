use std::{
    alloc::{alloc, dealloc, Layout},
    collections::HashMap,
    ptr::NonNull,
};

use crate::types::phi_type::PhiType;
use crate::mem::phi_mem_block::PhiMemBlock;

#[derive(Debug)]
pub struct PhiHeap {
    reference_map: HashMap<NonNull<u8>, PhiMemBlock>,
}
impl PhiHeap {
    pub fn new() -> Self {
        PhiHeap {
            reference_map: HashMap::new(),
        }
    }
    pub fn alloc_layout(&mut self, layout: Layout) -> NonNull<u8> {
        let ptr = unsafe { alloc(layout) };
        if ptr.is_null() {
            println!("Failed to allocate memory");
            std::alloc::handle_alloc_error(layout);
        }

        let ptr = unsafe { NonNull::new_unchecked(ptr) };
        self.reference_map.insert(ptr, PhiMemBlock::new(ptr, layout));
        ptr
    }
    pub fn alloc_type(&mut self, type_: PhiType) -> NonNull<u8> { 
        let layout = Layout::new::<PhiType>();
        let ptr = self.alloc_layout(layout);
        unsafe { std::ptr::write(ptr.as_ptr() as *mut PhiType, type_) };
        ptr
    }
    pub fn add_ref(&mut self, ptr: NonNull<u8>) {
        let block = self
            .reference_map
            .get_mut(&ptr)
            .expect("Pointer not found in heap");
        block.inc_ref();
    }

    pub fn release(&mut self, ptr: NonNull<u8>) {
        unsafe {
            let block = self
                .reference_map
                .get_mut(&ptr)
                .expect("Pointer not found in heap");
            block.dec_ref();

            if block.ref_count == 0 {
                dealloc(ptr.as_ptr(), block.layout);
                self.reference_map.remove(&ptr);
            }
        }
    }
    pub fn get<T>(&self, ptr: NonNull<u8>) -> T{
        self
            .reference_map
            .get(&ptr)
            .expect("Pointer not found in heap");
        unsafe { std::ptr::read(ptr.as_ptr() as *const T) }
    }
    pub fn len(&self) -> usize {
        self.reference_map.len()
    }

    pub fn is_empty(&self) -> bool {
        self.reference_map.is_empty()
    }
}