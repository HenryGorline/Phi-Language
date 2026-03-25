use cranelift::prelude::{Type, types::I64};

use crate::vm::{phic_vm::PhiCVM, phic_vm_error::PhiCVMError};

#[derive(Clone,Debug,PartialEq)]
pub enum PhiCIRLayout {
    Value(Type),
    Ref,
    Object(String)
}
impl PhiCIRLayout{
    pub fn raw(&self) -> Type{
        match self {
            PhiCIRLayout::Value(t) => t.clone(),
            PhiCIRLayout::Ref => I64,
            PhiCIRLayout::Object(_) => I64
        }
    }
    pub fn size(&self) -> u32{
        match self {
            PhiCIRLayout::Value(t) => t.bytes(),
            PhiCIRLayout::Ref => 8,
            PhiCIRLayout::Object(name) => 8
        }
    }
}