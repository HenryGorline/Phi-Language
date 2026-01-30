use crate::compiler::phi_compiler::PhiCompiler;
use crate::compiler::phi_runtime::{call_phi_bounds, call_phi_throw};
use crate::error::phi_error::{PhiError, PhiErrorType};
use crate::expr::phi_expr::PhiExpr;
use crate::expr::phi_value::PhiValue;
use crate::stmt::phi_block::PhiBlock;
use crate::sym::phi_symbol_table::PhiSymbolTable;
use crate::sym::phi_var::PhiVar;
use crate::types::phi_type::PhiType;
use cranelift::prelude::types::{I8, I64};
use cranelift::prelude::{
    Block, FunctionBuilder, InstBuilder, IntCC, MemFlags, StackSlotData, StackSlotKind, TrapCode,
    Value,
};
use cranelift_jit::JITModule;
use indexmap::IndexMap;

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
    ConstDecl(String, PhiExpr),

    Assign(String, PhiExpr),
    IndexAssign(String, PhiExpr, PhiExpr),
    PropertyAssign(String, String, PhiExpr),

    Eval(PhiExpr),
    Return(Option<PhiExpr>),
    Then(PhiBlock),
    If(Vec<(PhiExpr, PhiBlock)>, Option<PhiBlock>),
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
    pub fn pass_generics(&mut self, compiler: &mut PhiCompiler, jit: &mut JITModule, type_args: IndexMap<String, PhiType>) {
        match self{
            PhiStmt::VarDecl(name, expr) => {
                expr.pass_generics(compiler, jit, type_args.clone());
            }
            PhiStmt::ConstDecl(name, expr) => {
                expr.pass_generics(compiler, jit, type_args.clone());
            }
            PhiStmt::Assign(name, expr) => {
                expr.pass_generics(compiler, jit, type_args.clone());
            }
            PhiStmt::IndexAssign(name,index, expr) => {
                index.pass_generics(compiler, jit, type_args.clone());
                expr.pass_generics(compiler, jit, type_args.clone());
            }
            PhiStmt::PropertyAssign(name,field, expr) => {
                expr.pass_generics(compiler, jit, type_args.clone());
            }
            PhiStmt::Eval(expr) => {
                expr.pass_generics(compiler, jit, type_args.clone());
            }
            PhiStmt::Return(option) => {
                if let Some(expr) = option{
                    expr.pass_generics(compiler, jit, type_args.clone());
                }
            }
            PhiStmt::Then(block) => {
                for stmt in block.statements.iter_mut(){
                    stmt.pass_generics(compiler, jit, type_args.clone());
                }
            }
            PhiStmt::If(branches, else_block) => {
                for (cond, block) in branches.iter_mut(){
                    cond.pass_generics(compiler, jit, type_args.clone());
                    for stmt in block.statements.iter_mut(){
                        stmt.pass_generics(compiler, jit, type_args.clone());
                    }
                }
                if let Some(else_block) = else_block{
                    for stmt in else_block.statements.iter_mut(){
                        stmt.pass_generics(compiler, jit, type_args.clone());
                    }
                }
            }
            PhiStmt::For(expr, block) => {
                expr.pass_generics(compiler, jit, type_args.clone());
                for stmt in block.statements.iter_mut(){
                    stmt.pass_generics(compiler, jit, type_args.clone());
                }
            }
            PhiStmt::ForIndex(expr, stmt, block) => {
                expr.pass_generics(compiler, jit, type_args.clone());
                stmt.pass_generics(compiler, jit, type_args.clone());
                for stmt in block.statements.iter_mut(){
                    stmt.pass_generics(compiler, jit, type_args.clone());
                }
            }
            PhiStmt::Match(expr, cases) => {
                expr.pass_generics(compiler, jit, type_args.clone());
                for (cases, expr, block) in cases.iter_mut(){
                    for case in cases.iter_mut(){
                        match case{
                            PhiMatchCase::Expression(match_expr)=>{
                                match_expr.pass_generics(compiler, jit, type_args.clone());
                            }
                        }
                    }
                    if let Some(expr) = expr{
                        expr.pass_generics(compiler, jit, type_args.clone());
                    }
                    for stmt in block.statements.iter_mut(){
                        stmt.pass_generics(compiler, jit, type_args.clone());
                    }
                }
            }
            PhiStmt::Throw(expr) => {
                expr.pass_generics(compiler, jit, type_args.clone());
            }
            PhiStmt::ThrowIf(cond, expr) => {
                cond.pass_generics(compiler, jit, type_args.clone());
                expr.pass_generics(compiler, jit, type_args.clone());
            }
            _ =>{
                
            }

        }
    }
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
    pub fn compile_index_assign(
        &self,
        compiler: &mut PhiCompiler,
        module: &mut JITModule,
        symbols: &mut PhiSymbolTable,
        return_type: PhiType,
        builder: &mut FunctionBuilder,
        name: &str,
        index: &PhiExpr,
        expr: &PhiExpr,
    ) -> Result<(), PhiError> {
        let set_value =
            expr.compile_expr(compiler, module, symbols, return_type.clone(), builder)?;
        let var = symbols.get_var(name)?.clone();
        if !var.mutable {
            return Err(PhiError::new(
                format!("Variable '{}' is immutable; cannot be modified", name),
                PhiErrorType::InvalidOperation,
            ));
        }
        let index = index.compile_expr(compiler, module, symbols, return_type.clone(), builder)?;
        match var.type_decl.clone() {
            PhiType::Array(type_) => {
                let array = builder.ins().stack_load(I64, var.slot, 0);
                let ptr = builder.ins().load(I64, MemFlags::new(), array, 0);
                let size = builder.ins().load(I64, MemFlags::new(), array, 8);
                call_phi_bounds(compiler, module, builder, index.value, size);
                let offset = builder
                    .ins()
                    .imul_imm(index.value, type_.size(compiler)? as i64);
                let addr = builder.ins().iadd(ptr, offset);
                builder
                    .ins()
                    .store(MemFlags::new(), set_value.value, addr, 0);
                Ok(())
            }
            _ => Err(PhiError::new(
                format!("Cannot index non-array or string variable '{}'", name),
                PhiErrorType::InvalidOperation,
            )),
        }
    }

    pub fn compile_property_assign(
        &self,
        compiler: &mut PhiCompiler,
        module: &mut JITModule,
        symbols: &mut PhiSymbolTable,
        return_type: PhiType,
        builder: &mut FunctionBuilder,
        name: &str,
        property_name: &str,
        expr: &PhiExpr,
    ) -> Result<(), PhiError> {
        let var = symbols.get_var(name)?.clone();
        if !var.mutable {
            return Err(PhiError::new(
                format!(
                    "Object '{}' is immutable; its properties cannot be modified after instantiation",
                    name
                ),
                PhiErrorType::InvalidOperation,
            ));
        }
        let expr_value =
            expr.compile_expr(compiler, module, symbols, return_type.clone(), builder)?;
        match var.type_decl.clone() {
            PhiType::Custom(class,types) => {
                let class_name = if types.len() > 0{
                    format!("{}<{}>",class,types.iter().map(|x| x.to_string()).collect::<Vec<String>>().join(","))
                } else {
                    class.clone()
                };
                if let Some(class) = compiler.modules.last().unwrap().classes.get(&class_name) {
                    let ptr = builder.ins().stack_load(I64, var.slot, 0);
                    let mut offset = 0;

                    let type_ = class.get_property(property_name.to_string());
                    for property in class.parameters.iter() {
                        if *property.parameter.name == *property_name {
                            break;
                        }
                        offset += property.parameter.type_.size(compiler)? as i64;
                    }
                    type_.is(compiler, symbols, builder, expr_value.type_decl.clone())?;
                    let addr = builder.ins().iadd_imm(ptr, offset);
                    builder
                        .ins()
                        .store(MemFlags::new(), expr_value.value, addr, 0);
                    Ok(())
                } else {
                    Err(PhiError::new(
                        format!("Type '{}' does not exist", class),
                        PhiErrorType::InvalidOperation,
                    ))
                }
            }
            _ => {
                return Err(PhiError::new(
                    format!("Cannot access property of non-class variable '{}'", name),
                    PhiErrorType::InvalidOperation,
                ));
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
    pub fn compile_match(
        &self,
        compiler: &mut PhiCompiler,
        module: &mut JITModule,
        symbols: &mut PhiSymbolTable,
        return_type: PhiType,
        builder: &mut FunctionBuilder,
        expr: PhiExpr,
        cases: Vec<(Vec<PhiMatchCase>, Option<PhiExpr>, PhiBlock)>,
    ) -> Result<(), PhiError> {
        let value = expr.compile_expr(compiler, module, symbols, return_type.clone(), builder)?;
        let end = builder.create_block();
        for (cases, option, block) in cases.iter() {
            let then_block = builder.create_block();
            let next_block = builder.create_block();
            let mut condition = builder.ins().iconst(I8, 0);
            for match_case in cases {
                let case = match_case.compile(
                    compiler,
                    module,
                    symbols,
                    return_type.clone(),
                    builder,
                    value.clone(),
                )?;
                condition = builder.ins().bor(condition, case);
            }
            if let Some(option) = option {
                let option_value =
                    option.compile_expr(compiler, module, symbols, return_type.clone(), builder)?;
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
            symbols.new_scope();
            for stmt in block.statements.clone() {
                stmt.compile_stmt(
                    compiler,
                    module,
                    symbols,
                    return_type.clone(),
                    builder,
                    Some(end),
                    None,
                )?;
            }
            symbols.end_scope(compiler, module, builder)?;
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
        symbols: &mut PhiSymbolTable,
        return_type: PhiType,
        builder: &mut FunctionBuilder,
        expr: PhiExpr,
    ) -> Result<(), PhiError> {
        let expr_value =
            expr.compile_expr(compiler, module, symbols, return_type.clone(), builder)?;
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
        symbols: &mut PhiSymbolTable,
        return_type: PhiType,
        builder: &mut FunctionBuilder,
        cond: PhiExpr,
        expr: PhiExpr,
    ) -> Result<(), PhiError> {
        let cond_value =
            cond.compile_expr(compiler, module, symbols, return_type.clone(), builder)?;
        if cond_value.type_decl != PhiType::Bool {
            return Err(PhiError::new(
                format!(
                    "Cannot throw if non-boolean value of type '{}'",
                    cond_value.type_decl.to_string()
                ),
                PhiErrorType::InvalidOperation,
            ));
        }
        let expr_value =
            expr.compile_expr(compiler, module, symbols, return_type.clone(), builder)?;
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
            PhiStmt::IndexAssign(name, index, expr) => {
                self.compile_index_assign(
                    compiler,
                    module,
                    symbols,
                    return_type,
                    builder,
                    name,
                    index,
                    expr,
                )?;
            }
            PhiStmt::PropertyAssign(name, property, expr) => {
                self.compile_property_assign(
                    compiler,
                    module,
                    symbols,
                    return_type,
                    builder,
                    name,
                    property,
                    expr,
                )?;
            }
            PhiStmt::Eval(expr) => {
                expr.compile_expr(compiler, module, symbols, return_type, builder)?;
            }
            PhiStmt::Return(exprs) => {
                self.compile_return(
                    compiler,
                    module,
                    symbols,
                    return_type,
                    builder,
                    exprs.clone(),
                )?;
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
            PhiStmt::Match(expr, cases) => {
                self.compile_match(
                    compiler,
                    module,
                    symbols,
                    return_type,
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
            PhiStmt::Throw(expr) => self.compile_throw(
                compiler,
                module,
                symbols,
                return_type,
                builder,
                expr.clone(),
            )?,
            PhiStmt::ThrowIf(cond, expr) => self.compile_throw_if(
                compiler,
                module,
                symbols,
                return_type,
                builder,
                cond.clone(),
                expr.clone(),
            )?,
        }
        Ok(())
    }
}
