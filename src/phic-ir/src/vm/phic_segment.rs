use cranelift::prelude::FunctionBuilder;
use indexmap::IndexMap;
use crate::types::phic_type_decl::PhiCTypeDecl;
use crate::vm::{ir::phic_identifier::PhiCIdentifier, phic_instruction::PhiCInstruction};

#[derive(Clone, Debug, PartialEq)]
pub struct PhiCSegment<'a> {
    pub instructions: Vec<PhiCInstruction<'a>>,
}
impl<'a> PhiCSegment<'a> {
    pub fn new(instructions: Vec<PhiCInstruction<'a>>) -> Self {
        PhiCSegment { instructions }
    }
    pub fn insert(&mut self,instruction:PhiCInstruction<'a>) {
        self.instructions.push(instruction);
    }
}
