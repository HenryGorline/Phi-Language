use std::collections::HashMap;
use crate::mem::phic_mem_block::PhiCMemBlock;
use crate::mem::phic_mem_error::PhiCMemError;
use crate::mem::phic_mem_handle::{PhiCHandleType, PhiCMemHandle};
use crate::mem::phic_mem_layout::PhiCMemLayout;

#[derive(Clone,Debug)]
pub struct PhiCMemHeap{
    pub blocks : HashMap<*mut u8, PhiCMemBlock>,
    pub capacity: usize,
    pub size: usize
}
impl PhiCMemHeap{
    pub fn new(capacity:usize) -> PhiCMemHeap{
        PhiCMemHeap{
            blocks: HashMap::new(),
            capacity,
            size:0
        }
    }
    pub fn alloc<T:PhiCMemLayout>(&mut self,object:T,handle_type: PhiCHandleType) -> Result<PhiCMemHandle,PhiCMemError>{
        if self.size + object.size() > self.capacity{
            return Err(PhiCMemError::OutOfMemory);
        }
        let block = PhiCMemBlock::alloc(object.size());
        self.blocks.insert(block.ptr, block.clone());
        self.size += object.size();
        Ok(PhiCMemHandle::new(block.ptr,handle_type))
    }
    pub fn alloc_and_write<T:PhiCMemLayout>(&mut self,object:T,handle_type: PhiCHandleType) -> Result<PhiCMemHandle,PhiCMemError>{
        if self.size + object.size() > self.capacity{
            return Err(PhiCMemError::OutOfMemory);
        }
        let block = PhiCMemBlock::alloc(object.size());
        block.write(object)?;
        self.blocks.insert(block.ptr, block.clone());
        self.size += object.size();
        Ok(PhiCMemHandle::new(block.ptr,handle_type))
    }
    pub fn write<T:PhiCMemLayout>(&mut self,handle: PhiCMemHandle,object:T) -> Result<(),PhiCMemError>{
        if handle.handle_type == PhiCHandleType::ReadOnly{
            return Err(PhiCMemError::InvalidHandle);
        }
        let block = self.blocks.get(&handle.ptr).ok_or(PhiCMemError::UnknownPtr)?;
        if object.size() > block.size{
            return Err(PhiCMemError::InvalidLayout);
        }
        block.write(object)
    }
    pub fn read<T:PhiCMemLayout>(&self,handle:PhiCMemHandle) -> Result<T,PhiCMemError>{
        if handle.handle_type == PhiCHandleType::WriteOnly{
            return Err(PhiCMemError::InvalidHandle);
        }
        let block = self.blocks.get(&handle.ptr).ok_or(PhiCMemError::UnknownPtr)?;
        Ok(block.read::<T>())
    }
    pub fn dealloc(&mut self,handle:PhiCMemHandle) -> Result<(),PhiCMemError>{
        if handle.handle_type != PhiCHandleType::Any {
            return Err(PhiCMemError::InvalidHandle);
        }
        let block = self.blocks.remove(&handle.ptr).ok_or(PhiCMemError::UnknownPtr)?;
        self.size -= block.size;
        block.dealloc();
        Ok(())
    }
}
impl Drop for PhiCMemHeap {
    fn drop(&mut self) {
        if self.size == 0 {
            return;
        }
        eprintln!("Memory heap dropped with {} bytes of memory still allocated across {} blocks. Deallocating now.",self.size,self.blocks.len());
        for block in self.blocks.values(){
            block.dealloc();
        }
    }
}