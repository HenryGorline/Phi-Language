use cranelift::codegen::ir::Fact::Mem;
use cranelift::frontend::FunctionBuilder;
use cranelift::prelude::{InstBuilder, MemFlags, StackSlotData, StackSlotKind};
use cranelift::prelude::types::I64;
use cranelift_jit::JITModule;
use crate::core::ast::phic_block::PhiCBlock;
use crate::core::ast::phic_expr::PhiCExpr;
use crate::core::error::phic_error::{PhiCError, PhiCErrorType};
use crate::core::function::phic_context::PhiCContext;
use crate::core::phic_compiler::PhiCCompiler;
use crate::core::phic_tests::PhiCTests;
use crate::core::symbol::phic_var::{PhiCVar, PhiCVarType};
use crate::core::value::object::phic_data_structure::PhiCDataStructure;
use crate::core::value::phic_type::PhiCType;
use crate::core::value::phic_value::PhiCValue;

#[derive(Clone,Debug,PartialEq)]
pub enum PhiCStmt<'a> {
    Val(&'a str,PhiCType<'a>,Option<PhiCExpr<'a>>),
    Var(&'a str,PhiCExpr<'a>),
    MoveVar(&'a str,&'a str),
    Const(&'a str,PhiCExpr<'a>),
    Assign(&'a str,PhiCExpr<'a>),
    RefAssign(&'a str,PhiCExpr<'a>),
    ArrayAssign(&'a str,PhiCExpr<'a>,PhiCExpr<'a>),
    PropertyAssign(&'a str,&'a str,PhiCExpr<'a>),
    Return(Option<PhiCExpr<'a>>),

    If(Option<PhiCInitClause<'a>>,PhiCExpr<'a>,PhiCBlock<'a>,Option<PhiCBlock<'a>>),
    For(Option<PhiCInitClause<'a>>,PhiCExpr<'a>,PhiCBlock<'a>)
}
#[derive(Clone,Debug,PartialEq)]
pub enum PhiCInitClause<'a>{
    Val(&'a str,PhiCType<'a>,Option<PhiCExpr<'a>>),
    Var(&'a str,PhiCExpr<'a>),
    Assign(&'a str,PhiCExpr<'a>)
}
impl <'a> PhiCStmt<'a> {
    pub fn compile_stmt(&self, compiler: &mut PhiCCompiler<'a>, jit: &mut JITModule, context: &mut PhiCContext<'a>, builder: &mut FunctionBuilder) -> Result<(), PhiCError> {
        match self {
            PhiCStmt::Val(name, type_decl, expr) => {
                self.compile_val_stmt(compiler, jit, context, builder, name, type_decl.clone(), expr.clone())?;
            }
            PhiCStmt::Var(name, expr) => {
                self.compile_var_stmt(compiler, jit, context, builder, name, expr.clone())?;
            }
            PhiCStmt::MoveVar(left,right) => {
                self.compile_move_var_stmt(context, left, right)?;
            }
            PhiCStmt::Const(name, expr) => {
                self.compile_const_stmt(compiler, jit, context, builder, name, expr.clone())?;
            }
            PhiCStmt::Assign(name, expr) => {
                self.compile_assign_stmt(compiler, jit, context, builder, name, expr.clone())?;
            }
            PhiCStmt::RefAssign(name, expr) => {
                self.compile_ref_assign_stmt(compiler, jit, context, builder, name, expr.clone())?;
            }
            PhiCStmt::ArrayAssign(name, index, expr) => {
                self.compile_array_assign_stmt(compiler, jit, context, builder, name, index.clone(),expr.clone())?;
            }
            PhiCStmt::PropertyAssign(name,property,expr) => {
                self.compile_property_assign_stmt(compiler,jit,context,builder,name,property.clone(),expr.clone())?;
            }
            PhiCStmt::Return(expr) => {
                self.compile_return_stmt(compiler, jit, context, builder, expr)?;
            }
            PhiCStmt::If(clause, expr, then, else_) => {
                self.compile_if_stmt(compiler, jit, context, builder, clause.clone(), expr.clone(), then.clone(), else_.clone())?;
            }
            PhiCStmt::For(clause, expr, then) => {
                self.compile_for_stmt(compiler, jit, context, builder, clause.clone(), expr.clone(), then.clone())?;
            }
        }
        Ok(())
    }
    pub fn compile_val_stmt(&self, compiler: &mut PhiCCompiler<'a>, jit: &mut JITModule, context: &mut PhiCContext<'a>, builder: &mut FunctionBuilder, name: &'a str, type_decl: PhiCType<'a>, expr: Option<PhiCExpr<'a>>) -> Result<(), PhiCError> {
        if let Some(expr) = expr {
            let value = expr.compile_expr(compiler, jit, context, builder)?;
            PhiCTests::test_type_assign(compiler,builder,type_decl.clone(),value.clone())?;
            let slot = builder.create_sized_stack_slot(StackSlotData::new(
                StackSlotKind::ExplicitSlot,
                type_decl.size() as u32,
                1
            ));
            builder.ins().stack_store(value.value, slot, 0);
            context.symbols.insert_var(name, PhiCVar::new(type_decl, slot, PhiCVarType::Var(true)))?;
        }
        else {
            let slot = builder.create_sized_stack_slot(StackSlotData::new(
                StackSlotKind::ExplicitSlot,
                type_decl.size() as u32,
                1
            ));
            context.symbols.insert_var(name, PhiCVar::new(type_decl, slot, PhiCVarType::Var(false)))?;
        }
        Ok(())
    }
    pub fn compile_var_stmt(&self, compiler: &mut PhiCCompiler<'a>, jit: &mut JITModule, context: &mut PhiCContext<'a>, builder: &mut FunctionBuilder, name: &'a str, expr: PhiCExpr<'a>) -> Result<(), PhiCError> {
        let value = expr.compile_expr(compiler, jit, context, builder)?;
        let slot = builder.create_sized_stack_slot(StackSlotData::new(
            StackSlotKind::ExplicitSlot,
            value.type_decl.size() as u32,
            1
        ));
        builder.ins().stack_store(value.value, slot, 0);
        context.symbols.insert_var(name, PhiCVar::new(value.type_decl, slot, PhiCVarType::Var(true)))?;
        Ok(())
    }
    pub fn compile_move_var_stmt(&self, context: &mut PhiCContext<'a>, left: &'a str, right:&'a str) -> Result<(), PhiCError> {
        let input = context.symbols.get_var_mut(right)?.clone();
        let replaced = PhiCVar::new(input.type_decl.clone(),input.slot,PhiCVarType::Var(false));
        context.symbols.clear_var(right)?;
        context.symbols.insert_var(right,replaced)?;
        context.symbols.insert_var(left,PhiCVar::new(input.type_decl.clone(),input.slot,PhiCVarType::Var(true)))?;
        Ok(())
    }
    pub fn compile_const_stmt(&self, compiler: &mut PhiCCompiler<'a>, jit: &mut JITModule, context: &mut PhiCContext<'a>, builder: &mut FunctionBuilder, name: &'a str, expr: PhiCExpr<'a>) -> Result<(), PhiCError> {
        let value = expr.compile_expr(compiler, jit, context, builder)?;
        let slot = builder.create_sized_stack_slot(StackSlotData::new(
            StackSlotKind::ExplicitSlot,
            value.type_decl.size() as u32,
            1
        ));
        builder.ins().stack_store(value.value, slot, 0);
        context.symbols.insert_var(name, PhiCVar::new(value.type_decl, slot, PhiCVarType::Const))?;
        Ok(())
    }
    pub fn compile_assign_stmt(&self, compiler: &mut PhiCCompiler<'a>, jit: &mut JITModule, context: &mut PhiCContext<'a>, builder: &mut FunctionBuilder, name: &'a str, expr: PhiCExpr<'a>) -> Result<(), PhiCError> {
        let value = expr.compile_expr(compiler, jit, context, builder)?;
        let var = context.symbols.get_var(&name)?.clone();
        match var.var_type {
            PhiCVarType::Var(_) => {
                match var.type_decl.clone() {
                    _ => {
                        PhiCTests::test_type_assign(compiler,builder,var.type_decl.clone(),value.clone())?;
                        builder.ins().stack_store(value.value.clone(), var.slot, 0);
                    }
                }
            }
            PhiCVarType::Const => {
                Err(PhiCTests::err_const_reassign(name))?
            }
        }
        Ok(())
    }
    pub fn compile_ref_assign_stmt(&self, compiler: &mut PhiCCompiler<'a>, jit: &mut JITModule, context: &mut PhiCContext<'a>, builder: &mut FunctionBuilder, name: &'a str, expr: PhiCExpr<'a>) -> Result<(), PhiCError> {
        let value = expr.compile_expr(compiler, jit, context, builder)?;
        let var = context.symbols.get_var(&name)?.clone();
        match var.type_decl.clone(){
            PhiCType::Ref(inner_type) => {
                let address = builder.ins().stack_load(var.type_decl.raw(), var.slot, 0);
                PhiCTests::test_type_assign(compiler,builder,*inner_type,value.clone())?;
                builder.ins().store(MemFlags::new(),value.value,address,0);
            }
            _ => {
                return Err(PhiCTests::err_invalid_dereference(name))
            }
        }
        Ok(())
    }
    pub fn compile_array_assign_stmt(&self,compiler:&mut PhiCCompiler<'a>,jit:&mut JITModule,context:&mut PhiCContext<'a>,builder:&mut FunctionBuilder,name:&'a str,index:PhiCExpr<'a>,expr:PhiCExpr<'a>) -> Result<(),PhiCError>{
        let var = context.symbols.get_var(name)?.clone();
        let value = expr.compile_expr(compiler, jit, context, builder)?;
        match var.type_decl.clone(){
            PhiCType::Array(inner_type) => {
                PhiCTests::test_type_array(compiler,builder,*inner_type.clone(),value.clone())?;
                let index = index.compile_expr(compiler,jit,context,builder)?;
                match index.type_decl.clone(){
                    PhiCType::Int32 | PhiCType::Int64 => {
                        let addr = builder.ins().stack_load(var.type_decl.raw(), var.slot, 0);
                        let size = inner_type.size() as i64;
                        let offset = builder.ins().imul_imm(index.value,size);
                        let offset = builder.ins().sextend(I64,offset);
                        let ptr = builder.ins().iadd(addr,offset);
                        builder.ins().store(MemFlags::new(),value.value,ptr,0);
                        Ok(())
                    },
                    _ => {
                        Err(PhiCTests::err_invalid_index(index))
                    }
                }
            }
            _ => {
                Err(PhiCTests::err_invalid_indexing(name))
            }
        }
    }
    pub fn compile_property_assign_stmt(&self, compiler: &mut PhiCCompiler<'a>, jit: &mut JITModule, context: &mut PhiCContext<'a>, builder: &mut FunctionBuilder,name:&'a str, property:&'a str,expr: PhiCExpr<'a>) -> Result<(), PhiCError> {
        let var = context.symbols.get_var(name)?.clone();
        let value = expr.compile_expr(compiler,jit,context,builder)?;
        match var.type_decl.clone(){
            PhiCType::Object(class_name) => {
                let object = builder.ins().stack_load(var.type_decl.raw(), var.slot, 0);
                let class = compiler.get_class(class_name)?;
                let property = class.find(property)?;
                PhiCTests::test_type_property(compiler,builder,property.0.type_decl,value.clone())?;
                builder.ins().store(MemFlags::new(),value.value,object,property.1 as i32);
                Ok(())
            }
            _ => {
                Err(PhiCTests::err_invalid_indexing(name))
            }
        }
    }
    pub fn compile_return_stmt(&self, compiler: &mut PhiCCompiler<'a>, jit: &mut JITModule, context: &mut PhiCContext<'a>, builder: &mut FunctionBuilder, expr: &Option<PhiCExpr<'a>>) -> Result<(), PhiCError> {
        if let Some(expr) = expr {
            let value = expr.compile_expr(compiler, jit, context, builder)?;
            if let Some(return_type) = context.return_type.clone() {
                PhiCTests::test_type_return(compiler,builder,context,return_type,value.type_decl)?;
                builder.ins().return_(&[value.value]);
            }
            else {
                return Err(PhiCTests::err_void_return(context))
            }
        }
        else {
            builder.ins().return_(&[]);
        }
        Ok(())
    }
    pub fn compile_init_clause(&self, compiler: &mut PhiCCompiler<'a>, jit: &mut JITModule, context: &mut PhiCContext<'a>, builder: &mut FunctionBuilder, init: PhiCInitClause<'a>) -> Result<(), PhiCError> {
        match init {
            PhiCInitClause::Var(name,expr) => {
                self.compile_var_stmt(compiler, jit, context, builder, name, expr)?;
            }
            PhiCInitClause::Val(name,type_decl,expr) => {
                self.compile_val_stmt(compiler, jit, context, builder, name, type_decl, expr)?;
            }
            PhiCInitClause::Assign(name,expr) => {
                self.compile_assign_stmt(compiler, jit, context, builder, name, expr)?;
            }
        }
        Ok(())
    }
    pub fn compile_if_stmt(&self, compiler: &mut PhiCCompiler<'a>, jit: &mut JITModule, context: &mut PhiCContext<'a>, builder: &mut FunctionBuilder, init: Option<PhiCInitClause<'a>>, expr: PhiCExpr<'a>, then: PhiCBlock<'a>, else_: Option<PhiCBlock<'a>>) -> Result<(), PhiCError> {
        let then_block = builder.create_block();
        let else_block = builder.create_block();
        let end_block = builder.create_block();
        context.symbols.next_scope();
        if let Some(init) = init {
            self.compile_init_clause(compiler, jit, context, builder, init)?;
        }
        let value = expr.compile_expr(compiler, jit, context, builder)?;
        PhiCTests::test_type_expression(compiler,builder,String::from("Condition"),value.clone(),PhiCType::Bool)?;
        builder.ins().brif(value.value, then_block, &[], else_block, &[]);
        builder.switch_to_block(then_block);
        for stmt in then.statements.clone() {
            stmt.compile_stmt(compiler,jit,context,builder)?;
        }
        context.symbols.end_scope();
        if !then.is_terminated(){
            builder.ins().jump(end_block, &[]);
        }
        builder.switch_to_block(else_block);
        if let Some(else_branch) = else_{
            context.symbols.next_scope();
            for stmt in else_branch.statements.clone() {
                stmt.compile_stmt(compiler,jit,context,builder)?;
            }
            context.symbols.end_scope();
            if !else_branch.is_terminated(){
                builder.ins().jump(end_block, &[]);
            }
        }
        builder.switch_to_block(end_block);
        Ok(())
    }
    pub fn compile_for_stmt(&self, compiler: &mut PhiCCompiler<'a>, jit: &mut JITModule, context: &mut PhiCContext<'a>, builder: &mut FunctionBuilder, init: Option<PhiCInitClause<'a>>, expr: PhiCExpr<'a>, then: PhiCBlock<'a>) -> Result<(), PhiCError> {
        let loop_block = builder.create_block();
        let then_block = builder.create_block();
        let end_block = builder.create_block();
        context.symbols.next_scope();
        builder.ins().jump(loop_block, &[]);
        builder.switch_to_block(loop_block);
        if let Some(init) = init {
            self.compile_init_clause(compiler, jit, context, builder, init)?;
        }
        let value = expr.compile_expr(compiler, jit, context, builder)?;
        PhiCTests::test_type_expression(compiler,builder,String::from("Condition"),value.clone(),PhiCType::Bool)?;
        builder.ins().brif(value.value, then_block, &[], end_block, &[]);
        builder.switch_to_block(then_block);
        context.symbols.next_scope();
        for stmt in &then.statements {
            stmt.compile_stmt(
                compiler,
                jit,
                context,
                builder
            )?;
        }
        if !then.is_terminated() {
            context.symbols.end_scope();
            builder.ins().jump(loop_block, &[]);
        }
        builder.switch_to_block(end_block);
        Ok(())
    }
}