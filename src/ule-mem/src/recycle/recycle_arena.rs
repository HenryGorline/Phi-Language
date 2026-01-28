use crate::arena::Arena;
use crate::recycle::recycle_data::RecycleBlockData;
#[derive(Clone,Debug)]
pub struct RecycleArena{
    pub arena: Arena<RecycleBlockData>,
}