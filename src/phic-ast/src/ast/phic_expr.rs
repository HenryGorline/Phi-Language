use phic_ir::vm::{ir::phic_identifier::PhiCIdentifier, phic_instruction::PhiCInstruction, phic_segment::PhiCSegment};

#[derive(Clone,Debug,PartialEq)]
pub enum PhiCExpr<'a>{
    Bool(bool),
    Char(char),
    Float32(f32),
    Float64(f64),
    Int8(i64),
    Int16(i64),
    Int32(i64),
    Int64(i64),
    Qualifier(&'a str)
}
impl<'a> PhiCExpr<'a>{
    pub fn compile(&self,segment:&mut PhiCSegment<'a>) -> Result<(),String>{
        match self {
            PhiCExpr::Bool(b) => segment.instructions.push(PhiCInstruction::PushBool(PhiCIdentifier::new("abx"),*b)),
            PhiCExpr::Char(c) => segment.instructions.push(PhiCInstruction::PushChar(PhiCIdentifier::new("abx"),*c)),
            PhiCExpr::Float32(f) => segment.instructions.push(PhiCInstruction::PushFloat32(PhiCIdentifier::new("abx"),*f)),
            PhiCExpr::Float64(f) => segment.instructions.push(PhiCInstruction::PushFloat64(PhiCIdentifier::new("abx"),*f)),
            PhiCExpr::Int8(i) => segment.instructions.push(PhiCInstruction::PushInt8(PhiCIdentifier::new("abx"),*i)),
            PhiCExpr::Int16(i) => segment.instructions.push(PhiCInstruction::PushInt16(PhiCIdentifier::new("abx"),*i)),
            PhiCExpr::Int32(i) => segment.instructions.push(PhiCInstruction::PushInt32(PhiCIdentifier::new("abx"),*i)),
            PhiCExpr::Int64(i) => segment.instructions.push(PhiCInstruction::PushInt64(PhiCIdentifier::new("abx"),*i)),
            PhiCExpr::Qualifier(name) => segment.instructions.push(PhiCInstruction::Get(PhiCIdentifier::new(name),PhiCIdentifier::new("abx"))),
        }
        Ok(())
    }
}