use crate::compiler::phi_compiler::PhiCompiler;
use crate::compiler::phi_runtime::{call_phi_release, call_phi_throw};
use crate::error::phi_error::{PhiError, PhiErrorType};
use crate::expr::phi_expr::PhiExpr;
use crate::expr::phi_value::PhiValue;
use crate::func::phi_context::PhiFuncContext;
use crate::stmt::phi_block::PhiBlock;
use crate::sym::phi_var::PhiVar;
use crate::types::phi_type::PhiType;
use cranelift::prelude::types::{I8, I64};
use cranelift::prelude::{
    Block, FunctionBuilder, InstBuilder, IntCC, MemFlags, StackSlotData, StackSlotKind, TrapCode,
    Value,
};
use cranelift_jit::JITModule;
use indexmap::IndexMap;

#[derive(Clone, Debug, PartialEq)]
pub enum PhiStmt {
    VarDecl(String, PhiExpr),
    ConstDecl(String, PhiExpr),

    Assign(String, PhiExpr),
    PtrAssign(String, PhiExpr),
    OffsetAssign(String, PhiExpr, PhiExpr),
    Delete(PhiExpr),
    PropertyAssign(String, String, PhiExpr),
    Eval(PhiExpr),
    Return(Option<PhiExpr>),
    Then(PhiBlock),
    If(Vec<PhiStmt>, Vec<(PhiExpr, PhiBlock)>, Option<PhiBlock>),
    For(PhiExpr, PhiBlock),
    ForIndex(PhiExpr, Box<PhiStmt>, PhiBlock),
    Match(PhiExpr, Vec<(Vec<PhiMatchCase>, Option<PhiExpr>, PhiBlock)>),
    Break,
    Continue,

    Throw(PhiExpr),
    ThrowIf(PhiExpr, PhiExpr),
}
#[derive(Clone, Debug, PartialEq)]
pub enum PhiMatchCase {
    Expression(PhiExpr),
    EnumMatch(String, String, Vec<String>),
}
impl PhiMatchCase {
    pub fn compile(
        &self,
        compiler: &mut PhiCompiler,
        module: &mut JITModule,
        context: &mut PhiFuncContext,
        builder: &mut FunctionBuilder,
        value: PhiValue,
    ) -> Result<Value, PhiError> {
        match self {
            PhiMatchCase::Expression(match_expr) => {
                let match_value = match_expr.compile_expr(compiler, module, context, builder)?;
                value.type_decl.is_type(
                    compiler,
                    &mut context.symbols,
                    builder,
                    match_value.type_decl,
                )?;
                Ok(builder
                    .ins()
                    .icmp(IntCC::Equal, value.value, match_value.value))
            }
            PhiMatchCase::EnumMatch(enum_name, variant_name, field_names) => {
                let enum_ = compiler.get_enum(enum_name.to_string())?;
                let variant = enum_.variant(variant_name)?;
                let tag = builder.ins().load(I8, MemFlags::new(), value.value, 0);
                let mut current_offset = 1; // Start after the tag byte
                for (index, param) in variant.0.parameters.iter().enumerate() {
                    let offset_value = builder.ins().iconst(I64, current_offset);
                    let addr = builder.ins().iadd(value.value, offset_value);
                    let field_value = builder
                        .ins()
                        .load(param.to_raw()?, MemFlags::new(), addr, 0);
                    let slot = builder.create_sized_stack_slot(StackSlotData::new(
                        StackSlotKind::ExplicitSlot,
                        param.size(compiler)?,
                        1,
                    ));
                    builder.ins().stack_store(field_value, slot, 0);
                    context
                        .symbols
                        .insert_var(&field_names[index], PhiVar::new(param.clone(), slot, true));
                    current_offset += param.size(compiler)? as i64;
                }
                Ok(builder.ins().icmp_imm(IntCC::Equal, tag, variant.1 as i64))
            }
        }
    }
}
impl PhiStmt {
    pub fn pass_types(&mut self, compiler: &PhiCompiler, type_map: IndexMap<String,PhiType>) -> Result<(), PhiError> { 
        match self {
            PhiStmt::VarDecl(_, expr) | PhiStmt::ConstDecl(_, expr) | PhiStmt::Eval(expr) => {
                expr.pass_types(compiler,type_map.clone())?;
            }
            PhiStmt::Assign(_, expr)
            | PhiStmt::PtrAssign(_, expr)
            | PhiStmt::Delete(expr)
            | PhiStmt::PropertyAssign(_, _, expr)
            | PhiStmt::Return(Some(expr))
            | PhiStmt::Throw(expr) => {
                expr.pass_types(compiler, type_map.clone())?;
            }
            PhiStmt::If(init, branches, else_block) => {
                for stmt in init {
                    stmt.pass_types(compiler, type_map.clone())?;
                }
                for (cond, block) in branches {
                    cond.pass_types(compiler, type_map.clone())?;
                    block.pass_types(compiler, type_map.clone())?;
                }
                if let Some(else_block) = else_block {
                    else_block.pass_types(compiler, type_map.clone())?;
                }
            }
            PhiStmt::For(expr, block) => {
                expr.pass_types(compiler, type_map.clone())?;
                block.pass_types(compiler, type_map.clone())?;
            }
            PhiStmt::ForIndex(expr, update, block) => {
                expr.pass_types(compiler, type_map.clone())?;
                update.pass_types(compiler, type_map.clone())?;
                block.pass_types(compiler, type_map.clone())?;
            }
            PhiStmt::Match(expr, cases) => {
                expr.pass_types(compiler, type_map.clone())?;
                for (case_exprs, option, block) in cases {
                    if let Some(option) = option {
                        option.pass_types(compiler, type_map.clone())?;
                    }
                    block.pass_types(compiler, type_map.clone())?;
                }
            }
            _ => {}
        }
        Ok(())
    }
    pub fn compile_var(
        &self,
        compiler: &mut PhiCompiler,
        module: &mut JITModule,
        context: &mut PhiFuncContext,
        builder: &mut FunctionBuilder,
        name: &str,
        expr: PhiExpr,
    ) -> Result<(), PhiError> {
        let expr_value = expr.compile_expr(compiler, module, context, builder)?;
        let slot = builder.create_sized_stack_slot(StackSlotData::new(
            StackSlotKind::ExplicitSlot,
            expr_value.type_decl.size(&compiler)?,
            1,
        ));
        builder.ins().stack_store(expr_value.value, slot, 0);
        context
            .symbols
            .insert_var(name, PhiVar::new(expr_value.type_decl, slot, true));
        Ok(())
    }
    pub fn compile_const(
        &self,
        compiler: &mut PhiCompiler,
        module: &mut JITModule,
        context: &mut PhiFuncContext,
        builder: &mut FunctionBuilder,
        name: &str,
        expr: PhiExpr,
    ) -> Result<(), PhiError> {
        let expr_value = expr.compile_expr(compiler, module, context, builder)?;
        let slot = builder.create_sized_stack_slot(StackSlotData::new(
            StackSlotKind::ExplicitSlot,
            expr_value.type_decl.size(&compiler)?,
            1,
        ));
        builder.ins().stack_store(expr_value.value, slot, 0);
        context
            .symbols
            .insert_var(name, PhiVar::new(expr_value.type_decl, slot, false));
        Ok(())
    }
    pub fn compile_assign(
        &self,
        compiler: &mut PhiCompiler,
        module: &mut JITModule,
        context: &mut PhiFuncContext,
        builder: &mut FunctionBuilder,
        name: &str,
        expr: &PhiExpr,
    ) -> Result<(), PhiError> {
        let expr_value = expr.compile_expr(compiler, module, context, builder)?;
        let var = context.symbols.get_var(name)?.clone();
        if !var.mutable {
            return Err(PhiError::new(
                format!("Variable '{}' is immutable; cannot be reassigned", name),
                PhiErrorType::InvalidOperation,
            ));
        }
        match var.type_decl.clone() {
            PhiType::Ref(ptr_data) => {
                ptr_data.is_type(
                    compiler,
                    &mut context.symbols,
                    builder,
                    expr_value.type_decl,
                )?;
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
                var.type_decl.is_type(
                    compiler,
                    &mut context.symbols,
                    builder,
                    expr_value.type_decl,
                )?;
                builder.ins().stack_store(expr_value.value, var.slot, 0);
                Ok(())
            }
        }
    }
    pub fn compile_ptr_assign(
        &self,
        compiler: &mut PhiCompiler,
        module: &mut JITModule,
        context: &mut PhiFuncContext,
        builder: &mut FunctionBuilder,
        name: &str,
        expr: &PhiExpr,
    ) -> Result<(), PhiError> {
        let expr_value = expr.compile_expr(compiler, module, context, builder)?;
        let var = context.symbols.get_var(name)?.clone();
        if !var.mutable {
            return Err(PhiError::new(
                format!("Variable '{}' is immutable; cannot be reassigned", name),
                PhiErrorType::InvalidOperation,
            ));
        }
        match var.type_decl.clone() {
            PhiType::Ptr(ptr_data) => {
                ptr_data.is_type(
                    compiler,
                    &mut context.symbols,
                    builder,
                    expr_value.type_decl,
                )?;
                let ptr = builder.ins().stack_load(I64, var.slot, 0);
                builder
                    .ins()
                    .store(MemFlags::new(), expr_value.value, ptr, 0);
                Ok(())
            }
            _ => Err(PhiError::new(
                format!(
                    "Variable '{}' is not a pointer; cannot assign through pointer",
                    name
                ),
                PhiErrorType::InvalidOperation,
            )),
        }
    }
    pub fn compile_offset_assign(
        &self,
        compiler: &mut PhiCompiler,
        module: &mut JITModule,
        context: &mut PhiFuncContext,
        builder: &mut FunctionBuilder,
        name: &str,
        offset: &PhiExpr,
        expr: &PhiExpr,
    ) -> Result<(), PhiError> {
        let expr_value = expr.compile_expr(compiler, module, context, builder)?;
        let offset_value = offset.compile_expr(compiler, module, context, builder)?;
        let var = context.symbols.get_var(name)?.clone();
        if !var.mutable {
            return Err(PhiError::new(
                format!("Variable '{}' is immutable; cannot be reassigned", name),
                PhiErrorType::InvalidOperation,
            ));
        }
        match var.type_decl.clone() {
            PhiType::Span(ref_type) => {
                ref_type.is_type(
                    compiler,
                    &mut context.symbols,
                    builder,
                    expr_value.type_decl,
                )?;
                let ssa = builder.ins().stack_load(I64, var.slot, 0);
                let element_size = builder.ins().iconst(I64, ref_type.size(compiler)? as i64);
                let byte_offset = builder.ins().imul(offset_value.value, element_size);
                let offset_ptr = builder.ins().iadd(ssa, byte_offset);
                builder
                    .ins()
                    .store(MemFlags::new(), expr_value.value, offset_ptr, 0);
                Ok(())
            }
            _ => Err(PhiError::new(
                format!("Variable '{}' is not a span; cannot assign through offset", name),
                PhiErrorType::InvalidOperation,
            )),
        }
    }
    pub fn compile_delete(
        &self,
        compiler: &mut PhiCompiler,
        module: &mut JITModule,
        context: &mut PhiFuncContext,
        builder: &mut FunctionBuilder,
        name: &PhiExpr,
    ) -> Result<(), PhiError> {
        let value = name.compile_expr(compiler, module, context, builder)?;
        match value.type_decl {
            PhiType::Ptr(_) => {
                call_phi_release(compiler, module, builder, value.value);
            }
            _ => {}
        }
        Ok(())
    }

    pub fn compile_property_assign(
        &self,
        compiler: &mut PhiCompiler,
        module: &mut JITModule,
        context: &mut PhiFuncContext,
        builder: &mut FunctionBuilder,
        root: &str,
        property: &str,
        expr: &PhiExpr,
    ) -> Result<(), PhiError> {
        let set_value = expr.compile_expr(compiler, module, context, builder)?;
        let var = context.symbols.get_var(root)?.clone();
        if !var.mutable {
            return Err(PhiError::new(
                format!("Variable '{}' is immutable; cannot be modified", root),
                PhiErrorType::InvalidOperation,
            ));
        }
        match var.type_decl {
            PhiType::Class(class_name, vec) => {
                let class_name = if vec.is_empty() { class_name.clone() } else { format!("{}<{}>", class_name.clone(), vec.iter().map(|arg| arg.to_string()).collect::<Vec<String>>().join(",")) };
                let class = compiler.get_class(class_name)?;
                let field = class.offset(compiler, property)?;
                field.0.type_.is_type(
                    compiler,
                    &mut context.symbols,
                    builder,
                    set_value.type_decl.clone(),
                )?;
                let object = builder.ins().stack_load(I64, var.slot, 0);
                let addr = builder.ins().iadd_imm(object, field.1 as i64);
                builder
                    .ins()
                    .store(MemFlags::new(), set_value.value, addr, 0);
                Ok(())
            }
            _ => Err(PhiError::new(
                format!("Cannot assign property on non-class variable '{}'", root),
                PhiErrorType::InvalidOperation,
            )),
        }
    }

    pub fn compile_return(
        &self,
        compiler: &mut PhiCompiler,
        module: &mut JITModule,
        context: &mut PhiFuncContext,
        builder: &mut FunctionBuilder,
        expr: Option<PhiExpr>,
    ) -> Result<(), PhiError> {
        if let Some(expr) = expr {
            let expr_value = expr.compile_expr(compiler, module, context, builder)?;
            context.return_type.is_type(
                compiler,
                &mut context.symbols,
                builder,
                expr_value.type_decl,
            )?;
            builder.ins().return_(&[expr_value.value]);
        } else {
            if context.return_type != PhiType::Void {
                return Err(PhiError::new(
                    format!(
                        "Function requires return type '{}', but no value was returned",
                        context.return_type.to_string()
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
        context: &mut PhiFuncContext,
        builder: &mut FunctionBuilder,
        init: Vec<PhiStmt>,
        branches: Vec<(PhiExpr, PhiBlock)>,
        else_block: Option<PhiBlock>,
        break_block: Option<Block>,
        continue_block: Option<Block>,
    ) -> Result<(), PhiError> {
        let else_ = builder.create_block();
        let end = builder.create_block();
        for (i, (expr, block)) in branches.iter().enumerate() {
            context.symbols.new_scope();
            for stmt in &init {
                stmt.compile_stmt(
                    compiler,
                    module,
                    context,
                    builder,
                    break_block,
                    continue_block,
                )?;
            }
            let value = expr.compile_expr(compiler, module, context, builder)?;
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
            for stmt in &block.statements {
                stmt.compile_stmt(
                    compiler,
                    module,
                    context,
                    builder,
                    break_block,
                    continue_block,
                )?;
            }
            context.symbols.end_scope(compiler, module, builder)?;
            if !block.is_terminated() {
                builder.ins().jump(end, &[]);
            }
            builder.switch_to_block(next);
        }
        if let Some(else_block) = else_block {
            context.symbols.new_scope();
            for stmt in &else_block.statements {
                stmt.compile_stmt(
                    compiler,
                    module,
                    context,
                    builder,
                    break_block,
                    continue_block,
                )?;
            }
            context.symbols.end_scope(compiler, module, builder)?;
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
        context: &mut PhiFuncContext,
        builder: &mut FunctionBuilder,
        expr: PhiExpr,
        block: PhiBlock,
    ) -> Result<(), PhiError> {
        let loop_header = builder.create_block();
        let loop_body = builder.create_block();
        let end = builder.create_block();

        builder.ins().jump(loop_header, &[]);
        builder.switch_to_block(loop_header);

        let value = expr.compile_expr(compiler, module, context, builder)?;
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
        context.symbols.new_scope();
        for stmt in &block.statements {
            stmt.compile_stmt(
                compiler,
                module,
                context,
                builder,
                Some(end),
                Some(loop_header),
            )?;
        }
        if !block.is_terminated() {
            context.symbols.end_scope(compiler, module, builder)?;
            builder.ins().jump(loop_header, &[]);
        }
        builder.switch_to_block(end);
        Ok(())
    }
    pub fn compile_for_index(
        &self,
        compiler: &mut PhiCompiler,
        module: &mut JITModule,
        context: &mut PhiFuncContext,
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

        let value = expr.compile_expr(compiler, module, context, builder)?;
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
        context.symbols.new_scope();
        for stmt in &block.statements {
            stmt.compile_stmt(
                compiler,
                module,
                context,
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
            context,
            builder,
            break_block,
            continue_block,
        )?;
        builder.ins().jump(loop_header, &[]);
        if !block.is_terminated() {
            context.symbols.end_scope(compiler, module, builder)?;
        }
        builder.switch_to_block(end);
        Ok(())
    }
    pub fn compile_match(
        &self,
        compiler: &mut PhiCompiler,
        module: &mut JITModule,
        context: &mut PhiFuncContext,
        builder: &mut FunctionBuilder,
        expr: PhiExpr,
        cases: Vec<(Vec<PhiMatchCase>, Option<PhiExpr>, PhiBlock)>,
    ) -> Result<(), PhiError> {
        let value = expr.compile_expr(compiler, module, context, builder)?;
        let end = builder.create_block();
        for (cases, option, block) in cases.iter() {
            let then_block = builder.create_block();
            let next_block = builder.create_block();
            let mut condition = builder.ins().iconst(I8, 0);
            for match_case in cases {
                let case = match_case.compile(compiler, module, context, builder, value.clone())?;
                condition = builder.ins().bor(condition, case);
            }
            if let Some(option) = option {
                let option_value = option.compile_expr(compiler, module, context, builder)?;
                if option_value.type_decl != PhiType::Bool {
                    return Err(PhiError::new(
                        format!(
                            "Where expression has type '{}', which is not a boolean",
                            option_value.type_decl.to_string()
                        ),
                        PhiErrorType::InvalidOperation,
                    ));
                }
                condition = builder.ins().band(condition, option_value.value);
            }
            builder
                .ins()
                .brif(condition, then_block, &[], next_block, &[]);
            builder.switch_to_block(then_block);
            context.symbols.new_scope();
            for stmt in &block.statements {
                stmt.compile_stmt(compiler, module, context, builder, Some(end), None)?;
            }
            context.symbols.end_scope(compiler, module, builder)?;
            if !block.is_terminated() {
                builder.ins().jump(end, &[]);
            }
            builder.switch_to_block(next_block);
        }
        builder.ins().jump(end, &[]);
        builder.switch_to_block(end);
        Ok(())
    }

    pub fn compile_throw(
        &self,
        compiler: &mut PhiCompiler,
        module: &mut JITModule,
        context: &mut PhiFuncContext,
        builder: &mut FunctionBuilder,
        expr: PhiExpr,
    ) -> Result<(), PhiError> {
        let expr_value = expr.compile_expr(compiler, module, context, builder)?;
        if expr_value.type_decl != PhiType::Str {
            return Err(PhiError::new(
                format!(
                    "Cannot throw non-string value of type '{}'",
                    expr_value.type_decl.to_string()
                ),
                PhiErrorType::InvalidOperation,
            ));
        }
        call_phi_throw(compiler, module, builder, expr_value.value);
        builder.ins().trap(TrapCode::unwrap_user(1));
        Ok(())
    }
    pub fn compile_throw_if(
        &self,
        compiler: &mut PhiCompiler,
        module: &mut JITModule,
        context: &mut PhiFuncContext,
        builder: &mut FunctionBuilder,
        cond: PhiExpr,
        expr: PhiExpr,
    ) -> Result<(), PhiError> {
        let cond_value = cond.compile_expr(compiler, module, context, builder)?;
        if cond_value.type_decl != PhiType::Bool {
            return Err(PhiError::new(
                format!(
                    "Cannot throw if non-boolean value of type '{}'",
                    cond_value.type_decl.to_string()
                ),
                PhiErrorType::InvalidOperation,
            ));
        }
        let expr_value = expr.compile_expr(compiler, module, context, builder)?;
        if expr_value.type_decl != PhiType::Str {
            return Err(PhiError::new(
                format!(
                    "Cannot throw non-string value of type '{}'",
                    expr_value.type_decl.to_string()
                ),
                PhiErrorType::InvalidOperation,
            ));
        }
        let block = builder.create_block();
        let end = builder.create_block();
        builder.ins().brif(cond_value.value, block, &[], end, &[]);
        builder.switch_to_block(block);
        call_phi_throw(compiler, module, builder, expr_value.value);
        builder.ins().trap(TrapCode::unwrap_user(1));
        builder.switch_to_block(end);
        Ok(())
    }
    pub fn compile_stmt(
        &self,
        compiler: &mut PhiCompiler,
        module: &mut JITModule,
        context: &mut PhiFuncContext,
        builder: &mut FunctionBuilder,
        break_block: Option<Block>,
        continue_block: Option<Block>,
    ) -> Result<(), PhiError> {
        match self {
            PhiStmt::VarDecl(name, expr) => {
                self.compile_var(compiler, module, context, builder, name, expr.clone())?;
            }
            PhiStmt::ConstDecl(name, expr) => {
                self.compile_const(compiler, module, context, builder, name, expr.clone())?;
            }

            PhiStmt::Assign(name, expr) => {
                self.compile_assign(compiler, module, context, builder, name, expr)?;
            }
            PhiStmt::PtrAssign(name, expr) => {
                self.compile_ptr_assign(compiler, module, context, builder, name, expr)?;
            }
            PhiStmt::OffsetAssign(name, offset, expr) => {
                self.compile_offset_assign(compiler, module, context, builder, name, offset, expr)?;
            }
            PhiStmt::Delete(expr) => {
                self.compile_delete(compiler, module, context, builder, expr)?;
            }
            PhiStmt::PropertyAssign(root, property, expr) => {
                self.compile_property_assign(
                    compiler, module, context, builder, root, property, expr,
                )?;
            }
            PhiStmt::Eval(expr) => {
                expr.compile_expr(compiler, module, context, builder)?;
            }
            PhiStmt::Return(exprs) => {
                self.compile_return(compiler, module, context, builder, exprs.clone())?;
            }
            PhiStmt::Then(block) => {
                context.symbols.new_scope();
                for stmt in &block.statements {
                    stmt.compile_stmt(
                        compiler,
                        module,
                        context,
                        builder,
                        break_block,
                        continue_block,
                    )?;
                }
                context.symbols.end_scope(compiler, module, builder)?;
            }
            PhiStmt::If(init, branches, else_) => {
                self.compile_if(
                    compiler,
                    module,
                    context,
                    builder,
                    init.clone(),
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
                    context,
                    builder,
                    expr.clone(),
                    then.clone(),
                )?;
            }
            PhiStmt::ForIndex(expr, end, then) => {
                self.compile_for_index(
                    compiler,
                    module,
                    context,
                    builder,
                    expr.clone(),
                    *end.clone(),
                    then.clone(),
                    break_block,
                    continue_block,
                )?;
            }
            PhiStmt::Match(expr, cases) => {
                self.compile_match(
                    compiler,
                    module,
                    context,
                    builder,
                    expr.clone(),
                    cases.clone(),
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
            PhiStmt::Throw(expr) => {
                self.compile_throw(compiler, module, context, builder, expr.clone())?
            }
            PhiStmt::ThrowIf(cond, expr) => self.compile_throw_if(
                compiler,
                module,
                context,
                builder,
                cond.clone(),
                expr.clone(),
            )?,
        }
        Ok(())
    }
}
