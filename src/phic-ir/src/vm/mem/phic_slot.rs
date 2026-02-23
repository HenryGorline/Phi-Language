use crate::vm::phic_thread::PhiCThread;
use crate::vm::phic_vm_error::PhiCVMError;
use cranelift::codegen::ir::StackSlot;
use cranelift::prelude::{StackSlotData, StackSlotKind};
use crate::types::phic_type_decl::PhiCTypeDecl;

#[derive(Clone, Debug, PartialEq)]
pub struct PhiCSlot {
    pub type_decl: PhiCTypeDecl,
    pub slot: StackSlot,
}
impl PhiCSlot {
    pub fn new(type_decl: PhiCTypeDecl, thread: &mut PhiCThread) -> Result<PhiCSlot, PhiCVMError> {
        let slot = thread.builder.create_sized_stack_slot(StackSlotData::new(
            StackSlotKind::ExplicitSlot,
            type_decl.layout().size() as u32,
            1,
        ));
        Ok(PhiCSlot { type_decl, slot })
    }
}
