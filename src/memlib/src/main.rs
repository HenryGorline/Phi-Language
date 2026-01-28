use memlib::access::handle::{Handle, HandleType};
use memlib::arena::Arena;
use memlib::block_data::EmptyBlockData;

pub fn main(){
    let mut arena = Arena::new(4);
    let ptr0 = arena.alloc(4,EmptyBlockData::default()).unwrap();
    let handle = Handle::new(ptr0,HandleType::Any);
    handle.write(&mut arena,3).unwrap();
    let value = handle.read::<EmptyBlockData,u32>(&arena).unwrap();
    handle.dealloc(&mut arena).unwrap();
    println!("{}",value)
}