use cranelift_jit::JITModule;
use indexmap::IndexMap;
use crate::compiler::phi_compiler::PhiCompiler;
use crate::error::phi_error::PhiErrorType;
use crate::object::phi_object::PhiObject;
use crate::object::phi_sized::PhiSized;
use crate::types::phi_type::PhiType;
use crate::error::phi_error::PhiError;
use crate::func::phi_func::PhiFuncType;

#[derive(Clone, Debug, PartialEq)]
pub struct PhiEnum {
    pub name: String,
    pub object: PhiObject,
    pub traits: Vec<String>,
}
impl PhiEnum {
    pub fn new(
        name:String,
        object: PhiObject,
        traits: Vec<String>,
    ) -> PhiEnum {
        PhiEnum {
            name,
            object,
            traits
        }
    }
    pub fn size(&self, compiler: &PhiCompiler) -> Result<u32, PhiError> {
        let mut size = self.object.properties[0].type_.size(compiler)? as u32;
        for property in self.object.properties.iter().skip(1) {
            if property.type_.size(compiler)? > size {
                size = property.type_.size(compiler)? as u32;
            }
        }
        Ok(size)
    }
    pub fn has_property(&self,property_name:String) -> Result<(),PhiError>{
        if !self.object.properties.iter().any(
            |x: &crate::sym::phi_parameter::PhiParameter| {
                *x.name == *property_name
            },
        ) {
            return Err(PhiError::new(
                format!(
                    "Enum '{}' does not contain property '{}'",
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
    pub fn has_variant(&self,type_decl:PhiType) -> Result<(),PhiError>{
        if !self.object.properties.iter().any(|x|x.type_ == type_decl){
            return Err(PhiError::new(
                format!(
                    "Enum '{}' does not contain variant with type '{}'",
                    self.name, type_decl.to_string()
                ),
                PhiErrorType::InvalidOperation,
            ));
        }
        Ok(())
    }
    pub fn get_variant_index(&self,type_decl:PhiType) -> usize {
        self.object.properties.iter().position(|x|x.type_ == type_decl).unwrap()
    }
    pub fn get_variant_index_by_name(&self,name:String) -> usize {
        self.object.properties.iter().position(|x|x.name == name).unwrap()
    }
    pub fn is_virtual(&self) -> bool{
        self.object.implementation.functions.iter().any(|x| x.func_type == PhiFuncType::Virtual)
    }
    pub fn is_abstract(&self) -> bool{
        self.object.implementation.functions.iter().any(|x| x.func_type == PhiFuncType::Abstract)
    }
}
impl PhiSized for PhiEnum{
    fn size(&self, compiler: &PhiCompiler) -> Result<u32, PhiError> {
        let mut total_size = self.object.properties[0].type_.size(compiler)?;
        for property in self.object.properties.iter().skip(1) {
            if property.type_.size(compiler)? > total_size {
                total_size = property.type_.size(compiler)?;
            }
        }
        Ok(total_size)
    }
}