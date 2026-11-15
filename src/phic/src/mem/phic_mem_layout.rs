use std::fmt::Debug;

pub trait PhiCMemLayout: Clone + Copy + Debug {
    fn size(&self) -> usize;
    fn read(data: Vec<u8>) -> Self;
    fn write(&self) -> Vec<u8>;
}