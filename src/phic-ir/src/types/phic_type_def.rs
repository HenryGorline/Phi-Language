use cranelift::prelude::{Type, types::{F32, F64, I8, I16, I32, I64}};
use crate::types::phic_type_decl::PhiCTypeDecl;
use crate::types::phic_type_layout::PhiCTypeLayout;
use crate::vm::ir::phic_identifier::PhiCIdentifier;
use crate::vm::phic_vm::PhiCVM;

#[derive(Clone,Debug,PartialEq)]
pub struct PhiCTypeDef<'a>{
    pub parent: PhiCIdentifier<'a>,
}
impl <'a> PhiCTypeDef<'a>{
    pub fn to_string(&self) -> String {
        self.parent.string.to_string()
    }
    pub fn layout(&self,vm:&PhiCVM<'a>) -> PhiCTypeLayout {
        vm.types.get(&self.parent).unwrap().layout.clone()
    }
}