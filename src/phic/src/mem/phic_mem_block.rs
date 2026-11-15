use crate::mem::phic_mem_error::PhiCMemError;
use crate::mem::phic_mem_layout::PhiCMemLayout;

#[derive(Clone,Copy,Debug,PartialEq)]
pub struct PhiCMemBlock{
    pub ptr:*mut u8,
    pub size:usize
}
impl PhiCMemBlock{
    pub fn new(ptr:*mut u8,size:usize)->PhiCMemBlock{
        PhiCMemBlock{ptr, size}
    }
    pub fn alloc(size:usize) -> PhiCMemBlock{
        let layout = std::alloc::Layout::from_size_align(size, 1).unwrap();
        unsafe{
            let ptr = std::alloc::alloc(layout);
            PhiCMemBlock{ptr, size}
        }
    }
    pub fn dealloc(&self){
        let layout = std::alloc::Layout::from_size_align(self.size, 1).unwrap();
        unsafe{
            std::alloc::dealloc(self.ptr, layout);
        }
    }
    pub fn write<T:PhiCMemLayout>(&self,object:T) -> Result<(), PhiCMemError>{
        if object.size() > self.size{
            return Err(PhiCMemError::InvalidLayout);
        }
        unsafe{
            for byte in object.write().iter().enumerate(){
                std::ptr::write(self.ptr.add(byte.0), *byte.1);
            }
            Ok(())
        }
    }
    pub fn read<T:PhiCMemLayout>(&self) -> T {
        unsafe{
            let mut bytes = Vec::new();
            for byte in 0..self.size {
                bytes.push(*self.ptr.add(byte));
            }
            T::read(bytes)
        }
    }

}