use crate::ast::phic_ast_error::PhiCASTError;
use crate::ast::phic_block::PhiCBlock;
use crate::ast::phic_expr::PhiCExpr;
use phic_ir::vm::phic_instruction::{PhiCAccessOperands, PhiCVarOperands};
use phic_ir::vm::{phic_instruction::PhiCInstruction, phic_segment::PhiCSegment};

#[derive(Clone, Debug, PartialEq)]
pub enum PhiCStmt {
    VarDecl(String, PhiCExpr),
    ValDecl(String, PhiCExpr),
    Assign(String, PhiCExpr),
    DeRefAssign(String, PhiCExpr),
    SpanAssign(String, PhiCExpr, PhiCExpr),
    ObjectAssign(String, String, PhiCExpr),
    Return(Option<PhiCExpr>),
    Eval(PhiCExpr),

    If(
        Option<Box<PhiCStmt>>,
        PhiCExpr,
        Vec<PhiCStmt>,
        Option<Vec<PhiCStmt>>,
    ),
    For(
        Option<Box<PhiCStmt>>,
        PhiCExpr,
        Option<Box<PhiCStmt>>,
        Vec<PhiCStmt>,
    ),
}
impl PhiCStmt {
    pub fn compile_var_decl(&self, segment: &mut PhiCSegment, name: String, expr: &PhiCExpr) -> Result<(), PhiCASTError> {
        match expr {
            PhiCExpr::Qualifier(other_name) => {
                segment
                    .instructions
                    .push(PhiCInstruction::Val(other_name.clone()));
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
    pub fn compile(&self, segment: &mut PhiCSegment) -> Result<(), PhiCASTError> {
        match self {
            PhiCStmt::VarDecl(name, expr) => {
                self.compile_var_decl(segment, name.clone(), expr)?;
            }
            PhiCStmt::ValDecl(name, expr) => {
                expr.compile(segment)?;
                segment
                    .instructions
                    .push(PhiCInstruction::Var(name.clone(), PhiCVarOperands::Untyped(false)));
            }
            PhiCStmt::Assign(name, expr) => {
                expr.compile(segment)?;
                segment.instructions.push(PhiCInstruction::Set(name.clone()));
            }
            PhiCStmt::DeRefAssign(name, expr) => {
                expr.compile(segment)?;
                segment
                    .instructions
                    .push(PhiCInstruction::Get(name.clone(), PhiCAccessOperands::Load));
                segment.instructions.push(PhiCInstruction::StorePtr);
            }
            PhiCStmt::SpanAssign(name, expr, value) => {
                expr.compile(segment)?;
                value.compile(segment)?;
                segment
                    .instructions
                    .push(PhiCInstruction::Get(name.clone(), PhiCAccessOperands::Load));
                segment.instructions.push(PhiCInstruction::StoreArray);
            }
            PhiCStmt::ObjectAssign(name, field, expr) => {
                expr.compile(segment)?;
                segment
                    .instructions
                    .push(PhiCInstruction::Get(name.clone(), PhiCAccessOperands::Load));
                segment
                    .instructions
                    .push(PhiCInstruction::SetProperty(field.clone()));
            }
            PhiCStmt::Return(expr) => {
                if let Some(expr) = expr {
                    expr.compile(segment)?;
                }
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
                    .push(PhiCInstruction::Branch(String::from("then"), String::from("else")));
                segment.instructions.push(PhiCInstruction::Label(String::from("then")));
                segment.instructions.push(PhiCInstruction::NextScope);
                let then_block = PhiCBlock::new(then_block.clone());
                for stmt in then_block.statements.clone() {
                    stmt.compile(segment)?;
                }
                if !then_block.is_terminated() {
                    segment.instructions.push(PhiCInstruction::Jump(String::from("end")));
                }
                segment.instructions.push(PhiCInstruction::PrevScope);
                segment.instructions.push(PhiCInstruction::Label(String::from("else")));
                segment.instructions.push(PhiCInstruction::NextScope);
                if let Some(else_block) = else_block {
                    let else_block = PhiCBlock::new(else_block.clone());
                    for stmt in else_block.statements.clone() {
                        stmt.compile(segment)?;
                    }
                    if !else_block.is_terminated() {
                        segment.instructions.push(PhiCInstruction::Jump(String::from("end")));
                    }
                }
                segment.instructions.push(PhiCInstruction::PrevScope);
                segment.instructions.push(PhiCInstruction::PrevScope);
                segment.instructions.push(PhiCInstruction::Label(String::from("end")));
            }
            PhiCStmt::For(init, cond, update, block) => {
                segment.instructions.push(PhiCInstruction::NextScope);
                if let Some(stmt) = init {
                    stmt.compile(segment)?;
                }
                segment
                    .instructions
                    .push(PhiCInstruction::Jump(String::from("loopStart")));
                segment
                    .instructions
                    .push(PhiCInstruction::Label(String::from("loopStart")));
                cond.compile(segment)?;
                segment
                    .instructions
                    .push(PhiCInstruction::Branch(String::from("loopBody"), String::from("loopEnd")));
                segment
                    .instructions
                    .push(PhiCInstruction::Label(String::from("loopBody")));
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
                        .push(PhiCInstruction::Jump(String::from("loopStart")));
                }
                segment.instructions.push(PhiCInstruction::PrevScope);
                segment.instructions.push(PhiCInstruction::PrevScope);
                segment.instructions.push(PhiCInstruction::Label(String::from("loopEnd")));
            }
        }
        Ok(())
    }
}
