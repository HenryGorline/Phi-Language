use std::alloc::Layout;
use std::fmt::{Debug, Formatter};

pub trait PhiCMemLayout: Clone + Copy + Debug {
    fn size(&self) -> usize;
    fn read(data: Vec<u8>) -> Self;
    fn write(&self) -> Vec<u8>;
}
#[derive(Clone,Copy,Debug)]
pub struct PhiCDirectLayout{
    pub size: usize
}
impl PhiCDirectLayout{
    pub fn new(size: usize) -> PhiCDirectLayout{
        PhiCDirectLayout{
            size
        }
    }
}
impl PhiCMemLayout for PhiCDirectLayout {
    fn size(&self) -> usize {
        self.size
    }

    fn read(data: Vec<u8>) -> Self {
        todo!()
    }

    fn write(&self) -> Vec<u8> {
        todo!()
    }
}