use std::marker::PhantomData;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PhiCIdentifier<'a> {
    pub bytes: [u8; 8],
    phantom: PhantomData<&'a ()>,
}
impl<'a> PhiCIdentifier<'a> {
    pub fn new(bytes: [u8; 8]) -> PhiCIdentifier<'a> {
        PhiCIdentifier {
            bytes,
            phantom: PhantomData,
        }
    }
    pub fn from_string(name: &'a str) -> PhiCIdentifier<'a> {
        PhiCIdentifier::new(name.as_bytes().try_into().unwrap())
    }
    pub fn to_string(&self) -> String {
        String::from_utf8_lossy(&self.bytes).to_string()
    }
}
