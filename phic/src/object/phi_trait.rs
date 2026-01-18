use crate::object::phi_impl::PhiImpl;

#[derive(Clone, Debug, PartialEq)]
pub struct PhiTrait {
    pub name: String,
    pub implementation: PhiImpl
}
impl PhiTrait {
    pub fn new(name: String, implementation: PhiImpl) -> Self {
        Self { name, implementation }
    }
}