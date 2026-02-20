use std::marker::PhantomData;

#[derive(Clone,Copy,Debug,PartialEq,Eq,Hash)]
pub struct PhiCIdentifier<'a>{
    pub bytes:&'a [u8],
}
impl <'a> PhiCIdentifier<'a> {
    pub fn new(bytes:&'a [u8]) -> PhiCIdentifier<'a>{
        PhiCIdentifier{bytes}
    }
    pub fn to_string(&self) -> String{
        String::from_utf8(self.bytes.to_vec()).unwrap()
    }
}