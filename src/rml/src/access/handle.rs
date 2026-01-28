use std::ptr::NonNull;
use crate::arena::Arena;
use crate::block_data::BlockData;
use crate::memory_error::MemoryError;

#[derive(Clone,Debug)]
pub struct Handle<T : BlockData>{
    pub ptr : NonNull<u8>,
    pub type_ : HandleType,
}
#[derive(Clone,Debug,PartialEq)]
pub enum HandleType{
    Any,
    Readable,
    Writeable
}
impl <T : BlockData> Handle<T>{
    pub fn new(ptr: NonNull<u8>, type_:HandleType) -> Handle<T>{
        Handle{ptr,type_}
    }
    pub fn read<U>(&self, arena:Arena<T>) -> Result<T,MemoryError>{
        match self.type_{
            HandleType::Any | HandleType::Readable => {
                arena.read<T>(self.ptr)
            }
            _ => Err(MemoryError::InvalidHandle)
        }
    }
    pub fn write(&self, arena:Arena) -> Result<(),MemoryError>{
        match self.type_{
            HandleType::Any | HandleType::Writeable => {
                arena.write(ptr)
            }
            _ => Err(MemoryError::InvalidHandle)
        }
    }
}