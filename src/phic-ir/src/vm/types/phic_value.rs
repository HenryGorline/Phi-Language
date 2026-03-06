
use cranelift::{codegen::ir::StackSlot, prelude::{InstBuilder, Value}};
use crate::vm::{phic_thread::PhiCThread, phic_vm_error::PhiCVMError, types::phic_type::PhiCIRType};

#[derive(Clone,Debug,PartialEq)]
pub struct PhiCIRValue{
    pub type_decl: PhiCIRType,
    pub value: Value,
    pub slot: Option<StackSlot>
}
impl PhiCIRValue {
    pub fn new(type_decl: PhiCIRType, value: Value) -> PhiCIRValue{
        PhiCIRValue {
            type_decl,
            value,
            slot: None
        }
    }
    pub fn from_var(thread:&mut PhiCThread, name:String) -> Result<PhiCIRValue,PhiCVMError>{
        let var = thread.get_var(name.clone())?;
        let value = thread.builder.ins().stack_load(var.type_decl.layout().raw(), var.slot.unwrap(), 0);
        let var = thread.get_var_mut(name)?;
        let slot = var.slot.take();
        if let Some(slot) = slot{
            Ok(PhiCIRValue{type_decl:var.type_decl.clone(),value,slot:Some(slot)})
        }
        else{
            Ok(PhiCIRValue{type_decl:var.type_decl.clone(),value,slot:None})
        }
        
    }

}