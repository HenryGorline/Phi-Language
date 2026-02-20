
use crate::vm::phic_instruction::PhiCInstruction;

#[derive(Clone,Copy,Debug,PartialEq)]
pub struct PhiCSegment<'a>{
    pub instructions: &'a [PhiCInstruction<'a>]
}
impl <'a> PhiCSegment<'a> {
    pub fn new(instructions: &'a [PhiCInstruction<'a>]) -> Self {
        PhiCSegment {
            instructions
        }
    }
}