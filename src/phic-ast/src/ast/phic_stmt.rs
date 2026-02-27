use crate::ast::phic_block::PhiCBlock;
use crate::ast::phic_expr::PhiCExpr;
use phic_ir::vm::types::phic_type::PhiCIRType;
use phic_ir::vm::{phic_instruction::PhiCInstruction, phic_segment::PhiCSegment};

#[derive(Clone, Debug, PartialEq)]
pub enum PhiCStmt<'a> {
    VarDecl(&'a str, PhiCVarData<'a>),
    Assign(&'a str, PhiCExpr<'a>),
    Return(PhiCExpr<'a>),
    Eval(PhiCExpr<'a>),

    If(
        Option<Box<PhiCStmt<'a>>>,
        PhiCExpr<'a>,
        Vec<PhiCStmt<'a>>,
        Option<Vec<PhiCStmt<'a>>>,
    ),
}
#[derive(Clone, Debug, PartialEq)]
pub enum PhiCVarData<'a> {
    Value(PhiCExpr<'a>),
    Type(PhiCIRType<'a>),
    TypeValue(PhiCIRType<'a>, PhiCExpr<'a>),
}
impl<'a> PhiCStmt<'a> {
    pub fn compile(&self, segment: &mut PhiCSegment<'a>) -> Result<(), String> {
        match self {
            PhiCStmt::VarDecl(name, var_data) => match var_data.clone() {
                PhiCVarData::Value(expr) => {
                    expr.compile(segment)?;
                    segment.instructions.push(PhiCInstruction::Var(None, name));
                }
                PhiCVarData::Type(type_) => {
                    segment
                        .instructions
                        .push(PhiCInstruction::Var(Some(type_), name));
                }
                PhiCVarData::TypeValue(type_, expr) => {
                    expr.compile(segment)?;
                    segment
                        .instructions
                        .push(PhiCInstruction::Var(Some(type_), name));
                }
            },
            PhiCStmt::Assign(name, expr) => {
                expr.compile(segment)?;
                segment.instructions.push(PhiCInstruction::Set(name));
            }
            PhiCStmt::Return(expr) => {
                expr.compile(segment)?;
                segment.instructions.push(PhiCInstruction::Return);
            }
            PhiCStmt::Eval(expr) => {
                expr.compile(segment)?;
            }
            PhiCStmt::If(stmt, cond, then_block, else_block) => {
                segment.instructions.push(PhiCInstruction::NextScope);
                if let Some(stmt) = stmt {
                    stmt.compile(segment)?;
                }
                cond.compile(segment)?;
                segment
                    .instructions
                    .push(PhiCInstruction::Branch("then", "else"));
                segment.instructions.push(PhiCInstruction::Label("then"));
                segment.instructions.push(PhiCInstruction::NextScope);
                let then_block = PhiCBlock::new(then_block.clone());
                for stmt in then_block.statements.clone() {
                    stmt.compile(segment)?;
                }
                if !then_block.is_terminated(){
                    segment.instructions.push(PhiCInstruction::Jump("end"));
                }
                segment.instructions.push(PhiCInstruction::PrevScope);
                segment.instructions.push(PhiCInstruction::Label("else"));
                segment.instructions.push(PhiCInstruction::NextScope);
                if let Some(else_block) = else_block {
                    for stmt in else_block {
                        stmt.compile(segment)?;
                    }
                }
                segment.instructions.push(PhiCInstruction::Jump("end"));
                segment.instructions.push(PhiCInstruction::PrevScope);
                segment.instructions.push(PhiCInstruction::PrevScope);
                segment.instructions.push(PhiCInstruction::Label("end"));

            }
        }
        Ok(())
    }
}
