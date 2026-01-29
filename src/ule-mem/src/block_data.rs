pub trait BlockData : Clone + Default {

}
pub struct EmptyBlockData;

impl Clone for EmptyBlockData {
    fn clone(&self) -> EmptyBlockData {
        EmptyBlockData::default()
    }
}

impl Default for EmptyBlockData {
    fn default() -> EmptyBlockData {
        EmptyBlockData{}
    }
}

impl BlockData for EmptyBlockData {

}