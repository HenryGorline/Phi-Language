use phic_ir::vm::{phic_instruction::PhiCInstruction, phic_segment::PhiCSegment};
use phic_ir::vm::types::phic_type::PhiCIRType;
use crate::ast::phic_expr::PhiCExpr;

#[derive(Clone,Debug,PartialEq)]
pub enum PhiCStmt<'a>{
    VarDecl(&'a str,PhiCVarData<'a>),
    Assign(&'a str,PhiCExpr<'a>),
    Return(PhiCExpr<'a>),
    Eval(PhiCExpr<'a>),
}
#[derive(Clone,Debug,PartialEq)]
pub enum PhiCVarData<'a>{
    Value(PhiCExpr<'a>),
    Type(PhiCIRType<'a>),
    TypeValue(PhiCIRType<'a>,PhiCExpr<'a>)
}
impl <'a> PhiCStmt<'a>{
    pub fn compile(&self,segment:&mut PhiCSegment<'a>) -> Result<(),String>{
        match self {
            PhiCStmt::VarDecl(name,var_data) => {
                match var_data.clone(){
                    PhiCVarData::Value(expr) => {
                        expr.compile(segment)?;
                        segment.instructions.push(PhiCInstruction::Var(None,name));
                    }
                    PhiCVarData::Type(type_) => {
                        segment.instructions.push(PhiCInstruction::Var(Some(type_),name));
                    }
                    PhiCVarData::TypeValue(type_,expr) => {
                        expr.compile(segment)?;
                        segment.instructions.push(PhiCInstruction::Var(Some(type_),name));
                    }
                }
            },
            PhiCStmt::Assign(name,expr) => {
                expr.compile(segment)?;
                segment.instructions.push(PhiCInstruction::Set(name));
            },
            PhiCStmt::Return(expr) => {
                expr.compile(segment)?;
                segment.instructions.push(PhiCInstruction::Return);
            },
            PhiCStmt::Eval(expr) => {
                expr.compile(segment)?;
            }
        }
        Ok(())
    }
}