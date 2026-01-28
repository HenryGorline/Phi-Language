pub trait BlockData : Clone + Default {

}
#[derive(Debug,Clone)]
pub struct EmptyBlockData;

impl Default for EmptyBlockData {
    fn default() -> EmptyBlockData {
        EmptyBlockData{}
    }
}

impl BlockData for EmptyBlockData {

}