use std::marker::PhantomData;
use std::ptr::NonNull;
use crate::arena::Arena;
use crate::block_data::BlockData;
use crate::memory_error::MemoryError;

#[derive(Debug)]
pub struct Handle{
    pub ptr : NonNull<u8>,
    pub type_ : HandleType,
}
#[derive(Clone,Debug,PartialEq)]
pub enum HandleType{
    Any,
    Default,
    Readable,
    StaticWritable,
    DynamicWritable
}
impl Handle{
    pub fn new(ptr: NonNull<u8>, type_:HandleType) -> Handle{
        Handle{ptr,type_}
    }
    pub fn read<T : BlockData,U>(&self, arena:&Arena<T>) -> Result<U,MemoryError>{
        match self.type_{
            HandleType::Any | HandleType::Default | HandleType::Readable => {
                let value = arena.read::<U>(self.ptr)?;
                Ok(value)
            }
            _ => Err(MemoryError::InvalidHandle)
        }
    }
    pub fn write<T : BlockData, U:Sized>(&self, arena:&Arena<T>, value : U) -> Result<(),MemoryError>{
        match self.type_{
            HandleType::Any | HandleType::Default | HandleType::StaticWritable | HandleType::DynamicWritable => {
                arena.write::<U>(self.ptr,value)
            }
            _ => Err(MemoryError::InvalidHandle)
        }
    }
    pub fn dealloc<T : BlockData>(&self, arena:&mut Arena<T>) -> Result<(),MemoryError>{
        match self.type_{
            HandleType::Any | HandleType::DynamicWritable => {
                arena.dealloc(self.ptr)
            }
            _ => Err(MemoryError::InvalidHandle)
        }
    }
}