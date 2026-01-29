
use crate::error::phi_error::{PhiError, PhiErrorType};
use crate::object::phi_impl::PhiImpl;
use crate::sym::phi_parameter::PhiParameter;
use crate::types::phi_type::PhiType;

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
        pub fn has_property(&self,property_name:String) -> Result<(),PhiError>{
        if !self.properties.iter().any(
            |x: &crate::sym::phi_parameter::PhiParameter| {
                *x.name == *property_name
            },
        ) {
            return Err(PhiError::new(
                format!(
                    "Class '{}' does not contain property '{}'",
                    self.name, property_name
                ),
                PhiErrorType::InvalidOperation,
            ));
        }
        Ok(())
    }
    pub fn get_property(&self,property_name:String) -> PhiType{
        self
            .properties
            .iter()
            .find(|x| *x.name == *property_name)
            .unwrap()
            .type_.clone()
    }
}