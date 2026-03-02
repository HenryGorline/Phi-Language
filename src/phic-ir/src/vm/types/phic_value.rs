
use cranelift::{codegen::ir::StackSlot, prelude::{InstBuilder, Value}};
use crate::vm::{phic_thread::PhiCThread, phic_vm_error::PhiCVMError, types::phic_type::PhiCIRType};

#[derive(Clone,Debug,PartialEq)]
pub struct PhiCIRValue<'a>{
    pub type_decl: PhiCIRType<'a>,
    pub value: Value,
    pub slot: Option<StackSlot>
}
impl <'a>PhiCIRValue<'a> {
    pub fn new(type_decl: PhiCIRType<'a>, value: Value) -> PhiCIRValue<'a>{
        PhiCIRValue {
            type_decl,
            value,
            slot: None
        }
    }
    pub fn from_var(thread:&mut PhiCThread<'a>, name:&'a str) -> Result<PhiCIRValue<'a>,PhiCVMError>{
        let var = thread.get_var(name)?;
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