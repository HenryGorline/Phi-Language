use rml::arena::Arena;
use rml::block_data::EmptyBlockData;

pub fn main(){
    let mut arena = Arena::new(10);
    let ptr0 = arena.alloc(8,EmptyBlockData::default()).unwrap();
    let ptr1 = arena.alloc(2,EmptyBlockData::default()).unwrap();

}