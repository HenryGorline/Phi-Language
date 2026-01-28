use std::alloc::{alloc, dealloc, Layout};
use std::collections::HashMap;
use std::ptr::{read, write, NonNull};
use crate::block::Block;
use crate::block_data::BlockData;
use crate::memory_error::MemoryError;
use crate::tagged_block::{TaggedBlock};

#[derive(Clone,Debug)]
pub struct Arena<T : BlockData>{
    pub blocks : HashMap<NonNull<u8>,TaggedBlock<T>>,
    pub capacity : usize,
    pub size : usize,
}
impl<T : BlockData> Arena<T>{
    pub fn new(capacity : usize) -> Arena<T>{
        Arena{
            blocks : HashMap::new(),
            capacity,
            size : 0,
        }
    }
    pub fn alloc(&mut self, size: usize, data: T) -> Result<NonNull<u8>,MemoryError>{
        if self.size + size > self.capacity{
            return Err(MemoryError::OutOfMemory);
        }
        let layout = Layout::from_size_align(size, 1).unwrap();
        let ptr = unsafe { alloc(layout) };
        let block_ptr = NonNull::new(ptr).unwrap();
        let block = Block::new(block_ptr,layout);
        self.blocks.insert(block_ptr,TaggedBlock::new(block,data));
        self.size += size;
        Ok(block_ptr)
    }
    pub fn dealloc(&mut self, ptr: NonNull<u8>) -> Result<(),MemoryError>{
        let block = self.blocks.remove(&ptr);
        if let Some(block) = block{
            unsafe {
                dealloc(block.block.ptr.as_ptr(), block.block.layout);
                self.size -= block.block.layout.size();
                Ok(())
            }
        } else{
            Err(MemoryError::UnknownPtr)
        }
    }
    pub fn write<U:Sized>(&self, ptr: NonNull<u8>, data: U) -> Result<(),MemoryError>{
        let block = self.blocks.get(&ptr);
        if let Some(block) = block{
            if size_of::<U>() > block.block.layout.size(){
                return Err(MemoryError::SizeMismatch);
            }
            unsafe{
                write(block.block.ptr.as_ptr() as *mut U,data);
                Ok(())
            }
        }
        else {
            Err(MemoryError::UnknownPtr)
        }
    }
    pub fn read<U:Sized>(&self, ptr: NonNull<u8>) -> Result<(),MemoryError>{
        let block = self.blocks.get(&ptr);
        if let Some(block) = block{
            if size_of::<U>() > block.block.layout.size(){
                return Err(MemoryError::SizeMismatch);
            }
            unsafe{
                read(block.block.ptr.as_ptr() as *const U);
                Ok(())
            }
        }
        else {
            Err(MemoryError::UnknownPtr)
        }
    }
}
impl <T : BlockData> Drop for Arena<T> {
    fn drop(&mut self){
        for block_entry in self.blocks.clone().iter(){
            eprintln!("Block {:?} has not been deallocated. Deallocating now.",block_entry.0);
            self.dealloc(*block_entry.0);
        }
    }
}