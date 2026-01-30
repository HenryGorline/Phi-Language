
use crate::object::phi_impl::PhiImpl;
use crate::sym::phi_parameter::PhiParameter;

#[derive(Clone, Debug, PartialEq)]
pub struct PhiObject {
    pub name: String,
    pub properties: Vec<PhiParameter>,
    pub implementation: PhiImpl
}
impl PhiObject {
    pub fn new(name: String,properties:Vec<PhiParameter>,implementation:PhiImpl) -> PhiObject {
        PhiObject {
            name,
            properties,
            implementation
        }
    }

}