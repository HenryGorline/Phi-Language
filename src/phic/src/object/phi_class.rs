use cranelift_jit::JITModule;
use indexmap::IndexMap;
use crate::compiler::phi_compiler::PhiCompiler;
use crate::error::phi_error::PhiErrorType;
use crate::object::phi_object::PhiObject;
use crate::object::phi_sized::PhiSized;
use crate::types::phi_type::PhiType;
use crate::error::phi_error::PhiError;
use crate::expr::phi_expr::PhiExpr;
use crate::func::phi_func::PhiFuncType;

#[derive(Clone, Debug, PartialEq)]
pub struct PhiClass {
    pub name: String,

    pub object: PhiObject,
    pub traits: Vec<String>,
}
impl PhiClass {
    pub fn new(
        name:String,
        object: PhiObject,
        traits: Vec<String>
    ) -> PhiClass {
        PhiClass {
            name,
            object,
            traits
        }
    }
    pub fn has_property(&self,property_name:String) -> Result<(),PhiError>{
        if !self.object.properties.iter().any(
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
        self.object
            .properties
            .iter()
            .find(|x| *x.name == *property_name)
            .unwrap()
            .type_.clone()
    }
    pub fn is_virtual(&self) -> bool{
        self.object.implementation.functions.iter().any(|x| x.func_type == PhiFuncType::Virtual)
    }
    pub fn is_abstract(&self) -> bool{
        self.object.implementation.functions.iter().any(|x| x.func_type == PhiFuncType::Abstract)
    }
}
impl PhiSized for PhiClass {
    fn size(&self, compiler: &PhiCompiler) -> Result<u32, PhiError> {
        let mut total_size = 0;
        for property in self.object.properties.iter() {
            total_size += property.type_.size(compiler)?;
        }
        Ok(total_size)
    }
}