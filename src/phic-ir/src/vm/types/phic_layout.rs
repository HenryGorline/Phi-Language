use cranelift::prelude::{Type, types::I64};

use crate::vm::{phic_vm::PhiCVM, phic_vm_error::PhiCVMError};

#[derive(Clone,Debug,PartialEq)]
pub enum PhiCIRLayout<'a> {
    Value(Type),
    Ref,
    Object(&'a str)
}
impl <'a> PhiCIRLayout<'a>{
    pub fn raw(&self) -> Type{
        match self {
            PhiCIRLayout::Value(t) => t.clone(),
            PhiCIRLayout::Ref => I64,
            PhiCIRLayout::Object(_) => I64
        }
    }
    pub fn size(&self,module:&PhiCVM) -> Result<u32,PhiCVMError>{
        match self {
            PhiCIRLayout::Value(t) => Ok(t.bytes()),
            PhiCIRLayout::Ref => Ok(8),
            PhiCIRLayout::Object(name) => {
                let class = module.get_record(name).unwrap();
                class.size(module)
            }
        }
    }
}