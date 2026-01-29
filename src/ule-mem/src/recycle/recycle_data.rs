use crate::block_data::BlockData;

#[derive(Debug,Clone)]
pub struct RecycleBlockData {

}

impl Default for RecycleBlockData {
    fn default() -> Self {
        RecycleBlockData{}
    }
}

impl BlockData for RecycleBlockData {

}