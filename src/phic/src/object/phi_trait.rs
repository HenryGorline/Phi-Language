use crate::object::phi_impl::PhiImpl;
use crate::types::phi_type::PhiType;

#[derive(Clone, Debug, PartialEq)]
pub struct PhiTrait {
    pub name: String,
    pub implementation: PhiTraitImpl
}
#[derive(Clone, Debug, PartialEq)]
pub enum PhiTraitImpl{
    Types(Vec<PhiType>),
}
impl PhiTrait {
    pub fn new(name: String, implementation: PhiTraitImpl) -> Self {
        Self { name, implementation }
    }
}