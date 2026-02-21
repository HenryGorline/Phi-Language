use std::marker::PhantomData;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PhiCIdentifier<'a> {
    pub string: &'a str,
}
impl<'a> PhiCIdentifier<'a> {
    pub fn new(string:&'a str) -> PhiCIdentifier<'a> {
        PhiCIdentifier {
            string
        }
    }
}
