use crate::vm::phic_thread::PhiCThread;
use crate::vm::phic_vm_error::PhiCVMError;
use cranelift::codegen::ir::StackSlot;
use cranelift::prelude::{StackSlotData, StackSlotKind};
use crate::vm::types::phic_type::PhiCIRType;

#[derive(Clone, Debug, PartialEq)]
pub struct PhiCIRVar<'a>{
    pub type_decl: PhiCIRType<'a>,
    pub slot: Option<StackSlot>,
    pub mutability: Option<bool>,
}
impl <'a>PhiCIRVar<'a> {
    pub fn new(type_decl: PhiCIRType<'a>, thread: &mut PhiCThread,mutability:Option<bool>) -> Result<PhiCIRVar<'a>, PhiCVMError> {
        let slot = thread.builder.create_sized_stack_slot(StackSlotData::new(
            StackSlotKind::ExplicitSlot,
            type_decl.layout().size() as u32,
            1,
        ));
        Ok(PhiCIRVar { type_decl, slot:Some(slot), mutability})
    }
}
