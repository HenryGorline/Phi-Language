use crate::compiler::phi_compiler::PhiCompiler;
use crate::error::phi_error::{PhiError, PhiErrorType};
use crate::expr::phi_expr::PhiExpr;
use crate::expr::phi_value::PhiValue;
use crate::sym::phi_symbol_table::PhiSymbolTable;
use crate::sym::phi_var::PhiVar;
use crate::types::phi_type::PhiType;
use cranelift::prelude::types::{I64};
use cranelift::prelude::{
    Block, FunctionBuilder, InstBuilder, IntCC, MemFlags, StackSlotData, StackSlotKind,
    Value,
};
use cranelift_jit::JITModule;
use crate::stmt::phi_block::PhiBlock;

pub fn returns(stmts: Vec<PhiStmt>) -> bool {
    for stmt in stmts {
        if let PhiStmt::Return(_) = stmt {
            return true;
        }
    }
    false
}
#[derive(Clone, Debug, PartialEq)]
pub enum PhiStmt {
    VarDecl(String, PhiExpr),
    ValDecl(String, PhiExpr),
    ConstDecl(String, PhiExpr),

    Assign(String, PhiExpr),

    Then(PhiBlock),
    If(Vec<(PhiExpr, PhiBlock)>, Option<PhiBlock>),
    For(PhiExpr, PhiBlock),
    ForIndex(PhiExpr, Box<PhiStmt>, PhiBlock),
    Break,
    Continue,

    Eval(PhiExpr),
    Return(Option<PhiExpr>),
}
#[derive(Clone, Debug, PartialEq)]
pub enum PhiMatchCase {
    Expression(PhiExpr),
}
impl PhiMatchCase {
    pub fn compile(
        &self,
        compiler: &mut PhiCompiler,
        module: &mut JITModule,
        symbols: &mut PhiSymbolTable,
        return_type: PhiType,
        builder: &mut FunctionBuilder,
        value: PhiValue,
    ) -> Result<Value, PhiError> {
        match self {
            PhiMatchCase::Expression(match_expr) => {
                let match_value = match_expr.compile_expr(
                    compiler,
                    module,
                    symbols,
                    return_type.clone(),
                    builder,
                )?;
                value
                    .type_decl
                    .is(compiler, symbols, builder, match_value.type_decl.clone())?;
                Ok(builder
                    .ins()
                    .icmp(IntCC::Equal, value.value, match_value.value))
            }
        }
    }
}
impl PhiStmt {
    pub fn compile_var(
        &self,
        compiler: &mut PhiCompiler,
        module: &mut JITModule,
        symbols: &mut PhiSymbolTable,
        return_type: PhiType,
        builder: &mut FunctionBuilder,
        name: &str,
        expr: PhiExpr,
    ) -> Result<(), PhiError> {
        let expr_value = expr.compile_expr(compiler, module, symbols, return_type, builder)?;
        let slot = builder.create_sized_stack_slot(StackSlotData::new(
            StackSlotKind::ExplicitSlot,
            expr_value.type_decl.clone().size(&compiler)?,
            1,
        ));
        builder.ins().stack_store(expr_value.value, slot, 0);
        symbols.insert_var(name, PhiVar::new(expr_value.type_decl.clone(), slot, true));
        Ok(())
    }
    pub fn compile_val(
        &self,
        symbols: &mut PhiSymbolTable,
        name: &str,
        expr: PhiExpr,
    ) -> Result<(), PhiError> {
        if !expr.is_immediate(symbols){
            return Err(
                PhiError::new(
                    format!("Cannot assign value '{}' to non-immediate expression '{:?}'", name, expr),
                    PhiErrorType::InvalidAssignment,
                )
            )
        }
        symbols.insert_value(name, expr);
        Ok(())
    }
    
    pub fn compile_const(
        &self,
        compiler: &mut PhiCompiler,
        module: &mut JITModule,
        symbols: &mut PhiSymbolTable,
        return_type: PhiType,
        builder: &mut FunctionBuilder,
        name: &str,
        expr: PhiExpr,
    ) -> Result<(), PhiError> {
        let expr_value = expr.compile_expr(compiler, module, symbols, return_type, builder)?;
        let slot = builder.create_sized_stack_slot(StackSlotData::new(
            StackSlotKind::ExplicitSlot,
            expr_value.type_decl.clone().size(&compiler)?,
            1,
        ));
        builder.ins().stack_store(expr_value.value, slot, 0);
        symbols.insert_var(name, PhiVar::new(expr_value.type_decl.clone(), slot, false));
        Ok(())
    }
    pub fn compile_assign(
        &self,
        compiler: &mut PhiCompiler,
        module: &mut JITModule,
        symbols: &mut PhiSymbolTable,
        return_type: PhiType,
        builder: &mut FunctionBuilder,
        name: &str,
        expr: &PhiExpr,
    ) -> Result<(), PhiError> {
        let expr_value =
            expr.compile_expr(compiler, module, symbols, return_type.clone(), builder)?;
        let var = symbols.get_var(name)?.clone();
        match var.type_decl.clone() {
            PhiType::Ref(ptr_data) => {
                ptr_data
                    .type_
                    .is(compiler, symbols, builder, expr_value.type_decl.clone())?;
                let ptr = builder.ins().stack_load(I64, var.slot, 0);
                builder
                    .ins()
                    .store(MemFlags::new(), expr_value.value, ptr, 0);
                Ok(())
            }
            _ => {
                if !var.mutable {
                    return Err(PhiError::new(
                        format!("Variable '{}' is immutable; cannot be reassigned", name),
                        PhiErrorType::InvalidOperation,
                    ));
                }
                var.type_decl
                    .is(compiler, symbols, builder, expr_value.type_decl.clone())?;
                builder.ins().stack_store(expr_value.value, var.slot, 0);
                Ok(())
            }
        }
    }

    pub fn compile_return(
        &self,
        compiler: &mut PhiCompiler,
        module: &mut JITModule,
        symbols: &mut PhiSymbolTable,
        return_type: PhiType,
        builder: &mut FunctionBuilder,
        expr: Option<PhiExpr>,
    ) -> Result<(), PhiError> {
        if let Some(expr) = expr {
            let expr_value =
                expr.compile_expr(compiler, module, symbols, return_type.clone(), builder)?;
            if !return_type.is(compiler, symbols, builder, expr_value.type_decl.clone())? {
                return Err(PhiError::new(
                    format!(
                        "Type '{}' is not assignable to function return type '{}'",
                        expr_value.type_decl.to_string(),
                        return_type.to_string()
                    ),
                    PhiErrorType::InvalidAssignment,
                ));
            }
            builder.ins().return_(&[expr_value.value]);
        } else {
            if return_type != PhiType::Void {
                return Err(PhiError::new(
                    format!(
                        "Function requires return type '{}', but no value was returned",
                        return_type.to_string()
                    ),
                    PhiErrorType::InvalidAssignment,
                ));
            }
            builder.ins().return_(&[]);
        }
        Ok(())
    }
pub fn compile_if(
        &self,
        compiler: &mut PhiCompiler,
        module: &mut JITModule,
        symbols: &mut PhiSymbolTable,
        return_type: PhiType,
        builder: &mut FunctionBuilder,
        branches: Vec<(PhiExpr, PhiBlock)>,
        else_block: Option<PhiBlock>,
        break_block: Option<Block>,
        continue_block: Option<Block>,
    ) -> Result<(), PhiError> {
        let else_ = builder.create_block();
        let end = builder.create_block();
        for (i, (expr, block)) in branches.iter().enumerate() {
            let value =
                expr.compile_expr(compiler, module, symbols, return_type.clone(), builder)?;
            if value.type_decl != PhiType::Bool {
                return Err(PhiError::new(
                    format!(
                        "Condition expression has type '{}', which is not a boolean",
                        value.type_decl.to_string()
                    ),
                    PhiErrorType::InvalidOperation,
                ));
            }
            let then_block = builder.create_block();
            let next = if i == branches.len() - 1 {
                else_
            } else {
                builder.create_block()
            };
            builder.ins().brif(value.value, then_block, &[], next, &[]);
            builder.switch_to_block(then_block);
            symbols.new_scope();
            for stmt in block.statements.clone() {
                stmt.compile_stmt(
                    compiler,
                    module,
                    symbols,
                    return_type.clone(),
                    builder,
                    break_block,
                    continue_block,
                )?;
            }
            symbols.end_scope(compiler, module, builder)?;
            if !block.is_terminated() {
                builder.ins().jump(end, &[]);
            }
            builder.switch_to_block(next);
        }
        if let Some(else_block) = else_block {
            symbols.new_scope();
            for stmt in else_block.statements.clone() {
                stmt.compile_stmt(
                    compiler,
                    module,
                    symbols,
                    return_type.clone(),
                    builder,
                    break_block,
                    continue_block,
                )?;
            }
            symbols.end_scope(compiler, module, builder)?;
            if !else_block.is_terminated() {
                builder.ins().jump(end, &[]);
            }
        }
        builder.switch_to_block(end);
        Ok(())
    }
    pub fn compile_for(
        &self,
        compiler: &mut PhiCompiler,
        module: &mut JITModule,
        symbols: &mut PhiSymbolTable,
        return_type: PhiType,
        builder: &mut FunctionBuilder,
        expr: PhiExpr,
        block: PhiBlock,
    ) -> Result<(), PhiError> {
        let loop_header = builder.create_block();
        let loop_body = builder.create_block();
        let end = builder.create_block();

        builder.ins().jump(loop_header, &[]);
        builder.switch_to_block(loop_header);

        let value = expr.compile_expr(compiler, module, symbols, return_type.clone(), builder)?;
        if value.type_decl != PhiType::Bool {
            return Err(PhiError::new(
                format!(
                    "Condition expression has type '{}', which is not a boolean",
                    value.type_decl.to_string()
                ),
                PhiErrorType::InvalidOperation,
            ));
        }
        builder.ins().brif(value.value, loop_body, &[], end, &[]);
        builder.switch_to_block(loop_body);
        symbols.new_scope();
        for stmt in block.statements.clone() {
            stmt.compile_stmt(
                compiler,
                module,
                symbols,
                return_type.clone(),
                builder,
                Some(end),
                Some(loop_header),
            )?;
        }
        if !block.is_terminated() {
            symbols.end_scope(compiler, module, builder)?;
            builder.ins().jump(loop_header, &[]);
        }
        builder.switch_to_block(end);
        Ok(())
    }
    pub fn compile_for_index(
        &self,
        compiler: &mut PhiCompiler,
        module: &mut JITModule,
        symbols: &mut PhiSymbolTable,
        return_type: PhiType,
        builder: &mut FunctionBuilder,
        expr: PhiExpr,
        update: PhiStmt,
        block: PhiBlock,
        break_block: Option<Block>,
        continue_block: Option<Block>,
    ) -> Result<(), PhiError> {
        let loop_header = builder.create_block();
        let loop_body = builder.create_block();
        let loop_update = builder.create_block();
        let end = builder.create_block();

        builder.ins().jump(loop_header, &[]);
        builder.switch_to_block(loop_header);

        let value = expr.compile_expr(compiler, module, symbols, return_type.clone(), builder)?;
        if value.type_decl != PhiType::Bool {
            return Err(PhiError::new(
                format!(
                    "Condition expression has type '{}', which is not a boolean",
                    value.type_decl.to_string()
                ),
                PhiErrorType::InvalidOperation,
            ));
        }
        builder.ins().brif(value.value, loop_body, &[], end, &[]);
        builder.switch_to_block(loop_body);
        symbols.new_scope();
        for stmt in block.statements.clone() {
            stmt.compile_stmt(
                compiler,
                module,
                symbols,
                return_type.clone(),
                builder,
                Some(end),
                Some(loop_update),
            )?;
        }
        builder.ins().jump(loop_update, &[]);

        builder.switch_to_block(loop_update);
        update.compile_stmt(
            compiler,
            module,
            symbols,
            return_type.clone(),
            builder,
            break_block,
            continue_block,
        )?;
        builder.ins().jump(loop_header, &[]);
        if !block.is_terminated() {
            symbols.end_scope(compiler, module, builder)?;
        }
        builder.switch_to_block(end);
        Ok(())
    }
    pub fn compile_stmt(
        &self,
        compiler: &mut PhiCompiler,
        module: &mut JITModule,
        symbols: &mut PhiSymbolTable,
        return_type: PhiType,
        builder: &mut FunctionBuilder,
        break_block: Option<Block>,
        continue_block: Option<Block>,
    ) -> Result<(), PhiError> {
        match self {
            PhiStmt::VarDecl(name, expr) => {
                self.compile_var(
                    compiler,
                    module,
                    symbols,
                    return_type,
                    builder,
                    name,
                    expr.clone(),
                )?;
            }
            PhiStmt::ValDecl(name, expr) => {
                self.compile_val(
                    symbols,
                    name,
                    expr.clone(),
                )?;
            }
            PhiStmt::ConstDecl(name, expr) => {
                self.compile_const(
                    compiler,
                    module,
                    symbols,
                    return_type,
                    builder,
                    name,
                    expr.clone(),
                )?;
            }
            PhiStmt::Assign(name, expr) => {
                self.compile_assign(compiler, module, symbols, return_type, builder, name, expr)?;
            }
            PhiStmt::Eval(expr) => {
                expr.compile_expr(compiler, module, symbols, return_type, builder)?;
            }
            PhiStmt::Return(exprs) => {
                self.compile_return(compiler, module, symbols, return_type, builder, exprs.clone())?;
            }
            PhiStmt::Then(block) => {
                symbols.new_scope();
                for stmt in block.statements.clone() {
                    stmt.compile_stmt(
                        compiler,
                        module,
                        symbols,
                        return_type.clone(),
                        builder,
                        break_block,
                        continue_block,
                    )?;
                }
                symbols.end_scope(compiler, module, builder)?;
            }
            PhiStmt::If(branches, else_) => {
                self.compile_if(
                    compiler,
                    module,
                    symbols,
                    return_type,
                    builder,
                    branches.clone(),
                    else_.clone(),
                    break_block,
                    continue_block,
                )?;
            }
            PhiStmt::For(expr, then) => {
                self.compile_for(
                    compiler,
                    module,
                    symbols,
                    return_type,
                    builder,
                    expr.clone(),
                    then.clone(),
                )?;
            }
            PhiStmt::ForIndex(expr, end, then) => {
                self.compile_for_index(
                    compiler,
                    module,
                    symbols,
                    return_type,
                    builder,
                    expr.clone(),
                    *end.clone(),
                    then.clone(),
                    break_block,
                    continue_block,
                )?;
            }
            PhiStmt::Break => {
                if let Some(block) = break_block {
                    builder.ins().jump(block, &[]);
                }
            }
            PhiStmt::Continue => {
                if let Some(block) = continue_block {
                    builder.ins().jump(block, &[]);
                }
            }
        }
        Ok(())
    }
}
