use std::ptr::NonNull;
use crate::block::Block;
use crate::block_data::BlockData;

#[derive(Debug,Clone)]
pub struct TaggedBlock<T : BlockData>{
    pub block: Block,
    pub data: T
}
impl<T : BlockData> TaggedBlock<T>{
    pub fn new(block: Block, data:T) -> TaggedBlock<T>{
        TaggedBlock{
            block,
            data
        }
    }
}