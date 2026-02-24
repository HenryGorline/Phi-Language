use crate::vm::{ir::phic_identifier::PhiCIdentifier, phic_instruction::PhiCInstruction};

#[derive(Clone, Debug, PartialEq)]
pub struct PhiCSegment<'a> {
    pub instructions: Vec<PhiCInstruction<'a>>,
}
impl<'a> PhiCSegment<'a> {
    pub fn new(instructions: Vec<PhiCInstruction<'a>>) -> Self {
        PhiCSegment { instructions }
    }
    pub fn registered() -> PhiCSegment<'a> {
        return PhiCSegment::new(vec![PhiCInstruction::Reg(PhiCIdentifier::new("abx"))]);
    }
}
