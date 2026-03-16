
use crate::vm::{phic_instruction::PhiCInstruction};

#[derive(Clone, Debug, PartialEq)]
pub struct PhiCSegment {
    pub instructions: Vec<PhiCInstruction>,
}
impl PhiCSegment {
    pub fn new(instructions: Vec<PhiCInstruction>) -> Self {
        PhiCSegment { instructions }
    }
    pub fn insert(&mut self,instruction:PhiCInstruction) {
        self.instructions.push(instruction);
    }
    pub fn is_mutator(&self) -> bool {
        for instruction in &self.instructions {
            match instruction {
                PhiCInstruction::SetObject(object,_) => {
                    if object == "this" {
                        return true;
                    }
                },
                _ => (),
            }
        }
        false
    }
}
