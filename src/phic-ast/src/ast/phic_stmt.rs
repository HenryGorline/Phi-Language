use phic_ir::vm::{phic_instruction::PhiCInstruction, phic_segment::PhiCSegment};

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
                segment.instructions.push(PhiCInstruction::Var(name));
            },
            PhiCStmt::Assign(name,expr) => {
                expr.compile(segment)?;
                segment.instructions.push(PhiCInstruction::Set(name));
            },
            PhiCStmt::Return(expr) => {
                expr.compile(segment)?;
                segment.instructions.push(PhiCInstruction::Return);
            },
        }
        Ok(())
    }
}