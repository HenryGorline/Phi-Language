use crate::ast::phic_ast_error::PhiCASTError;
use crate::ast::phic_block::PhiCBlock;
use crate::ast::phic_expr::PhiCExpr;
use phic_ir::vm::phic_instruction::{PhiCAccessOperands, PhiCVarOperands};
use phic_ir::vm::types::phic_type::PhiCIRType;
use phic_ir::vm::types::phic_value::PhiCIRValue;
use phic_ir::vm::{phic_instruction::PhiCInstruction, phic_segment::PhiCSegment};

#[derive(Clone, Debug, PartialEq)]
pub enum PhiCStmt {
    VarDecl(String, Option<PhiCIRType>, PhiCExpr),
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

    Assert(PhiCExpr, Vec<PhiCStmt>),
    Switch(Option<Box<PhiCStmt>>, PhiCExpr, Vec<PhiCSwitchBranch>),
    For(
        Option<Box<PhiCStmt>>,
        PhiCExpr,
        Option<Box<PhiCStmt>>,
        Vec<PhiCStmt>,
    ),
}
#[derive(Clone, Debug, PartialEq)]
pub struct PhiCSwitchBranch {
    pub case: Vec<PhiCSwitchCase>,
    pub block: PhiCBlock,
}
impl PhiCSwitchBranch {
    pub fn new(cases: Vec<PhiCSwitchCase>, block: PhiCBlock) -> PhiCSwitchBranch {
        PhiCSwitchBranch { case: cases, block }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub enum PhiCSwitchCase {
    Expr(PhiCExpr),
}
impl PhiCSwitchCase {
    pub fn compile(
        &self,
        segment: &mut PhiCSegment,
    ) -> Result<(), PhiCASTError> {
        match self {
            PhiCSwitchCase::Expr(match_expr) => {
                match_expr.compile(segment)?;
                segment.instructions.push(PhiCInstruction::Eq);
            }
        }
        Ok(())
    }
}
impl PhiCStmt {
    pub fn compile_var_decl(
        &self,
        segment: &mut PhiCSegment,
        name: &str,
        type_decl: Option<PhiCIRType>,
        expr: &PhiCExpr,
    ) -> Result<(), PhiCASTError> {
        match expr {
            PhiCExpr::Qualifier(other_name) => {
                segment
                    .instructions
                    .push(PhiCInstruction::Mov(other_name.to_string()));
                if let Some(type_decl) = type_decl {
                    segment
                        .instructions
                        .push(PhiCInstruction::As(type_decl.clone()));
                }
                segment.instructions.push(PhiCInstruction::Var(
                    name.to_string(),
                    PhiCVarOperands::Valued,
                ));
            }
            _ => {
                expr.compile(segment)?;
                if let Some(type_decl) = type_decl {
                    segment
                        .instructions
                        .push(PhiCInstruction::As(type_decl.clone()));
                }
                segment.instructions.push(PhiCInstruction::Var(
                    name.to_string(),
                    PhiCVarOperands::Untyped(true),
                ));
            }
        }
        Ok(())
    }
    pub fn compile_assign(
        &self,
        segment: &mut PhiCSegment,
        name: &str,
        expr: &PhiCExpr,
    ) -> Result<(), PhiCASTError> {
        match expr {
            PhiCExpr::Qualifier(other_name) => {
                segment
                    .instructions
                    .push(PhiCInstruction::Mov(other_name.to_string()));
                segment
                    .instructions
                    .push(PhiCInstruction::Set(name.to_string()));
            }
            _ => {
                expr.compile(segment)?;
                segment
                    .instructions
                    .push(PhiCInstruction::Set(name.to_string()));
            }
        }
        Ok(())
    }
    pub fn compile(&self, segment: &mut PhiCSegment) -> Result<(), PhiCASTError> {
        match self {
            PhiCStmt::VarDecl(name, type_decl, expr) => {
                self.compile_var_decl(segment, name, type_decl.clone(), expr)?;
            }
            PhiCStmt::ValDecl(name, expr) => {
                expr.compile(segment)?;
                segment.instructions.push(PhiCInstruction::Var(
                    name.to_string(),
                    PhiCVarOperands::Untyped(false),
                ));
            }
            PhiCStmt::Assign(name, expr) => {
                self.compile_assign(segment, name, expr)?;
            }
            PhiCStmt::DeRefAssign(name, expr) => {
                expr.compile(segment)?;
                segment.instructions.push(PhiCInstruction::Get(
                    name.to_string(),
                    PhiCAccessOperands::Load,
                ));
                segment.instructions.push(PhiCInstruction::StorePtr);
            }
            PhiCStmt::SpanAssign(name, expr, value) => {
                expr.compile(segment)?;
                value.compile(segment)?;
                segment.instructions.push(PhiCInstruction::Get(
                    name.to_string(),
                    PhiCAccessOperands::Load,
                ));
                segment.instructions.push(PhiCInstruction::StoreArray);
            }
            PhiCStmt::ObjectAssign(name, field, expr) => {
                expr.compile(segment)?;
                segment.instructions.push(PhiCInstruction::SetObject(
                    name.to_string(),
                    field.to_string(),
                ));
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
                segment.instructions.push(PhiCInstruction::Branch(
                    "then".to_string(),
                    "else".to_string(),
                ));
                segment
                    .instructions
                    .push(PhiCInstruction::Label("then".to_string()));
                segment.instructions.push(PhiCInstruction::NextScope);
                for stmt in then_block {
                    stmt.compile(segment)?;
                }
                let then_block = PhiCBlock::new(then_block.to_vec());
                if !then_block.is_terminated() {
                    segment
                        .instructions
                        .push(PhiCInstruction::Jump("end".to_string()));
                }
                segment.instructions.push(PhiCInstruction::PrevScope);
                segment
                    .instructions
                    .push(PhiCInstruction::Label("else".to_string()));
                segment.instructions.push(PhiCInstruction::NextScope);
                if let Some(else_block) = else_block {
                    for stmt in else_block {
                        stmt.compile(segment)?;
                    }
                    let else_block = PhiCBlock::new(else_block.to_vec());
                    if !else_block.is_terminated() {
                        segment
                            .instructions
                            .push(PhiCInstruction::Jump("end".to_string()));
                    }
                }
                segment.instructions.push(PhiCInstruction::PrevScope);
                segment.instructions.push(PhiCInstruction::PrevScope);
                segment
                    .instructions
                    .push(PhiCInstruction::Label("end".to_string()));
            }
            PhiCStmt::Assert(cond, block) => {
                segment.instructions.push(PhiCInstruction::NextScope);
                cond.compile(segment)?;
                segment.instructions.push(PhiCInstruction::Branch(
                    "end".to_string(),
                    "then".to_string(),
                ));
                segment
                    .instructions
                    .push(PhiCInstruction::Label("then".to_string()));
                for stmt in block {
                    stmt.compile(segment)?;
                }
                let then_block = PhiCBlock::new(block.clone());
                if !then_block.is_terminated() {
                    return Err(PhiCASTError::InvalidBlock(String::from(
                        "Assertion block must be terminated",
                    )));
                }
                segment
                    .instructions
                    .push(PhiCInstruction::Label("end".to_string()));
            }
            PhiCStmt::Switch(init, expr, branches) => {
                segment.instructions.push(PhiCInstruction::NextScope);
                if let Some(init) = init {
                    init.compile(segment)?;
                }
                expr.compile(segment)?;
                
                let switch_end_label = "switchEnd";
                let default_label = "switchDefault";

                for (branch_index, branch) in branches.iter().enumerate() {
                    let branch_label = format!("branch{}", branch_index);
                    for (case_index, case) in branch.case.iter().enumerate() {
                        let case_match_label = format!("case{}_{}", branch_index, case_index);
                        let next_case_label = format!("nextCase{}_{}", branch_index, case_index);
                        segment.instructions.push(PhiCInstruction::Dup);
                        case.compile(segment)?;
                        segment.instructions.push(PhiCInstruction::Branch(
                            case_match_label.clone(),
                            next_case_label.clone(),
                        ));
                        segment.instructions.push(PhiCInstruction::Label(case_match_label));
                        segment.instructions.push(PhiCInstruction::Jump(branch_label.clone()));
                        segment.instructions.push(PhiCInstruction::Label(next_case_label));
                    }
                }
                segment.instructions.push(PhiCInstruction::Jump(default_label.to_string()));

                // Generate branch bodies
                for (branch_index, branch) in branches.iter().enumerate() {
                    let branch_label = format!("branch{}", branch_index);
                    segment.instructions.push(PhiCInstruction::Label(branch_label));

                    for branch_stmt in branch.block.statements.clone() {
                        branch_stmt.compile(segment)?;
                    }
                    segment.instructions.push(PhiCInstruction::Jump(switch_end_label.to_string()));
                }

                // Default case - clean up the original value
                segment.instructions.push(PhiCInstruction::Label(default_label.to_string()));
                segment.instructions.push(PhiCInstruction::Pop);

                segment.instructions.push(PhiCInstruction::Label(switch_end_label.to_string()));
            }
            PhiCStmt::For(init, cond, update, block) => {
                segment
                    .instructions
                    .push(PhiCInstruction::Jump("loopStart".to_string()));
                segment.instructions.push(PhiCInstruction::NextScope);
                if let Some(stmt) = init {
                    stmt.compile(segment)?;
                }
                segment
                    .instructions
                    .push(PhiCInstruction::Label("loopStart".to_string()));
                cond.compile(segment)?;
                segment.instructions.push(PhiCInstruction::Branch(
                    "loopBody".to_string(),
                    "loopEnd".to_string(),
                ));
                segment
                    .instructions
                    .push(PhiCInstruction::Label("loopBody".to_string()));
                for stmt in block {
                    stmt.compile(segment)?;
                }
                let block = PhiCBlock::new(block.to_vec());
                if let Some(update) = update {
                    update.compile(segment)?;
                }
                if !block.is_terminated() {
                    segment
                        .instructions
                        .push(PhiCInstruction::Jump("loopStart".to_string()));
                }
                segment.instructions.push(PhiCInstruction::PrevScope);
                segment
                    .instructions
                    .push(PhiCInstruction::Label("loopEnd".to_string()));
            }
        }
        Ok(())
    }
}
