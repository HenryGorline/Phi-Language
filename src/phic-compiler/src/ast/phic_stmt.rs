use crate::ast::phic_ast_error::PhiCASTError;
use crate::ast::phic_block::PhiCBlock;
use crate::ast::phic_expr::PhiCExpr;
use phic_ir::vm::phic_instruction::{PhiCAccessOperands, PhiCVarOperands};
use phic_ir::vm::{phic_instruction::PhiCInstruction, phic_segment::PhiCSegment};

#[derive(Clone, Debug, PartialEq)]
pub enum PhiCStmt<'a> {
    VarDecl(&'a str, PhiCExpr<'a>),
    ValDecl(&'a str, PhiCExpr<'a>),
    Assign(&'a str, PhiCExpr<'a>),
    DeRefAssign(&'a str, PhiCExpr<'a>),
    SpanAssign(&'a str, PhiCExpr<'a>, PhiCExpr<'a>),
    ObjectAssign(&'a str, &'a str, PhiCExpr<'a>),
    Return(PhiCExpr<'a>),
    Eval(PhiCExpr<'a>),

    If(
        Option<Box<PhiCStmt<'a>>>,
        PhiCExpr<'a>,
        Vec<PhiCStmt<'a>>,
        Option<Vec<PhiCStmt<'a>>>,
    ),
    For(
        Option<Box<PhiCStmt<'a>>>,
        PhiCExpr<'a>,
        Option<Box<PhiCStmt<'a>>>,
        Vec<PhiCStmt<'a>>,
    ),
}
impl<'a> PhiCStmt<'a> {
    pub fn compile_var_decl(&self, segment: &mut PhiCSegment<'a>, name: &'a str, expr: &PhiCExpr<'a>) -> Result<(), PhiCASTError> {
        match expr {
            PhiCExpr::Qualifier(other_name) => {
                segment
                    .instructions
                    .push(PhiCInstruction::Val(other_name));
                segment
                    .instructions
                    .push(PhiCInstruction::Var(name, PhiCVarOperands::Valued));
            }
            _ => {
                expr.compile(segment)?;
                segment
                    .instructions
                    .push(PhiCInstruction::Var(name, PhiCVarOperands::Untyped(true)));
            }
        }
        Ok(())
    }
    pub fn compile(&self, segment: &mut PhiCSegment<'a>) -> Result<(), PhiCASTError> {
        match self {
            PhiCStmt::VarDecl(name, expr) => {
                self.compile_var_decl(segment, name, expr)?;
            }
            PhiCStmt::ValDecl(name, expr) => {
                expr.compile(segment)?;
                segment
                    .instructions
                    .push(PhiCInstruction::Var(name, PhiCVarOperands::Untyped(false)));
            }
            PhiCStmt::Assign(name, expr) => {
                expr.compile(segment)?;
                segment.instructions.push(PhiCInstruction::Set(name));
            }
            PhiCStmt::DeRefAssign(name, expr) => {
                expr.compile(segment)?;
                segment
                    .instructions
                    .push(PhiCInstruction::Get(name, PhiCAccessOperands::Load));
                segment.instructions.push(PhiCInstruction::StorePtr);
            }
            PhiCStmt::SpanAssign(name, expr, value) => {
                expr.compile(segment)?;
                value.compile(segment)?;
                segment
                    .instructions
                    .push(PhiCInstruction::Get(name, PhiCAccessOperands::Load));
                segment.instructions.push(PhiCInstruction::StoreArray);
            }
            PhiCStmt::ObjectAssign(name, field, expr) => {
                expr.compile(segment)?;
                segment
                    .instructions
                    .push(PhiCInstruction::Get(name, PhiCAccessOperands::Load));
                segment
                    .instructions
                    .push(PhiCInstruction::SetProperty(field));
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
                if !then_block.is_terminated() {
                    segment.instructions.push(PhiCInstruction::Jump("end"));
                }
                segment.instructions.push(PhiCInstruction::PrevScope);
                segment.instructions.push(PhiCInstruction::Label("else"));
                segment.instructions.push(PhiCInstruction::NextScope);
                if let Some(else_block) = else_block {
                    let else_block = PhiCBlock::new(else_block.clone());
                    for stmt in else_block.statements.clone() {
                        stmt.compile(segment)?;
                    }
                    if !else_block.is_terminated() {
                        segment.instructions.push(PhiCInstruction::Jump("end"));
                    }
                }
                segment.instructions.push(PhiCInstruction::PrevScope);
                segment.instructions.push(PhiCInstruction::PrevScope);
                segment.instructions.push(PhiCInstruction::Label("end"));
            }
            PhiCStmt::For(init, cond, update, block) => {
                segment.instructions.push(PhiCInstruction::NextScope);
                if let Some(stmt) = init {
                    stmt.compile(segment)?;
                }
                segment
                    .instructions
                    .push(PhiCInstruction::Jump("loopStart"));
                segment
                    .instructions
                    .push(PhiCInstruction::Label("loopStart"));
                cond.compile(segment)?;
                segment
                    .instructions
                    .push(PhiCInstruction::Branch("loopBody", "end"));
                segment
                    .instructions
                    .push(PhiCInstruction::Label("loopBody"));
                segment.instructions.push(PhiCInstruction::NextScope);
                let block = PhiCBlock::new(block.clone());
                for stmt in block.statements.clone() {
                    stmt.compile(segment)?;
                }
                if let Some(update) = update {
                    update.compile(segment)?;
                }
                if !block.is_terminated() {
                    segment
                        .instructions
                        .push(PhiCInstruction::Jump("loopStart"));
                }
                segment.instructions.push(PhiCInstruction::PrevScope);
                segment.instructions.push(PhiCInstruction::PrevScope);
                segment.instructions.push(PhiCInstruction::Label("end"));
            }
        }
        Ok(())
    }
}
