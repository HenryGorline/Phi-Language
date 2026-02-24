use phic_ir::vm::{ir::phic_identifier::PhiCIdentifier, phic_instruction::PhiCInstruction, phic_segment::PhiCSegment};

use crate::ast::phic_expr::PhiCExpr;

#[derive(Clone,Debug,PartialEq)]
pub enum PhiCStmt<'a>{
    VarDecl(&'a str,PhiCExpr<'a>),
    Assign(&'a str,PhiCExpr<'a>),
    Return(PhiCExpr<'a>),
}

impl <'a> PhiCStmt<'a>{
    pub fn compile(&self,segment:&mut PhiCSegment<'a>) -> Result<(),String>{
        match self {
            PhiCStmt::VarDecl(name,expr) => {
                expr.compile(segment)?;
                segment.instructions.push(PhiCInstruction::Var(PhiCIdentifier::new(name),PhiCIdentifier::new("abx")));
            },
            PhiCStmt::Assign(name,expr) => {
                expr.compile(segment)?;
                segment.instructions.push(PhiCInstruction::Set(PhiCIdentifier::new(name),PhiCIdentifier::new("abx")));
            },
            PhiCStmt::Return(expr) => {
                expr.compile(segment)?;
                segment.instructions.push(PhiCInstruction::Return(PhiCIdentifier::new("abx")));
            },
        }
        Ok(())
    }

}