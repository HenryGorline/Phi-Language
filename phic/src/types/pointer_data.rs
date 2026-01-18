use crate::types::phi_type::PhiType;

#[derive(Clone, Debug, PartialEq)]
pub struct PointerData {
    pub type_:Box<PhiType>,
    pub address_type: AddressType,
}
impl  PointerData {
    pub fn new(type_: Box<PhiType>, address_type: AddressType) -> PointerData {
        PointerData { type_, address_type }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub enum AddressType {
    Heap,
    Stack,
}