use std::fmt::format;
use cranelift::frontend::{FunctionBuilder, FunctionBuilderContext};
use cranelift::prelude::{AbiParam, InstBuilder, Signature, StackSlotData, StackSlotKind};
use cranelift_jit::JITModule;
use cranelift_module::{Linkage, Module};
use cranelift_native::builder;
use crate::core::ast::phic_expr::{PhiCExpr, PhiCLiteralExpr};
use crate::core::ast::phic_stmt::PhiCStmt;
use crate::core::error::phic_error::{PhiCError, PhiCErrorType};
use crate::core::function::phic_context::{PhiCContext, PhiCContextType};
use crate::core::function::phic_function::PhiCFunction;
use crate::core::namespace::phic_namespace::{PhiCNamespace, PhiCNamespaceMember};
use crate::core::namespace::phic_output::PhiCOutput;
use crate::core::phic_runtime::initialize_phi_module;
use crate::core::symbol::phic_symbol_table::PhiCSymbolTable;
use crate::core::symbol::phic_var::{PhiCVar, PhiCVarType};
use crate::core::value::phic_type::PhiCType;
use crate::core::value::phic_value::PhiCValue;
use crate::mem::phic_mem_heap::PhiCMemHeap;

pub struct PhiCCompiler<'a>{
    pub heap: PhiCMemHeap,
    pub namespaces: Vec<PhiCNamespace<'a>>
}
impl <'a> PhiCCompiler<'a>{
    pub fn new() -> Self {
        Self {
            heap: PhiCMemHeap::new(1024),
            namespaces: Vec::new()
        }
    }
    pub fn get_function(&self,name: &'a str) -> Result<PhiCFunction<'a>, PhiCError> {
        self.namespaces.last().unwrap().functions.get(name).ok_or(PhiCError::new(PhiCErrorType::UnknownIdentifier, format!("Function '{}' not found", name))).cloned()
    }
    pub fn check_type_assign(&mut self,builder:&mut FunctionBuilder,type_decl:PhiCType,value:PhiCValue) -> Result<(),PhiCError>{
        if !type_decl.is(self, builder, value.type_decl.clone()) {
            return Err(PhiCError::new(PhiCErrorType::InvalidValue, format!("Cannot assign value of type '{}' to variable of type '{}'", value.type_decl.to_string(), type_decl.to_string())))
        }
        Ok(())
    }
    pub fn check_type_return(&mut self,builder:&mut FunctionBuilder,context:&mut PhiCContext<'a>,return_type:PhiCType,type_decl:PhiCType) -> Result<(),PhiCError>{
        if !return_type.is(self, builder, type_decl.clone()) {
            return Err(PhiCError::new(PhiCErrorType::InvalidValue, format!("Function '{}' has return type '{}', but return value has type '{}'", context.name, return_type.to_string(), type_decl.to_string())));
        }
        Ok(())
    }
    pub fn check_type_expression(&mut self,builder:&mut FunctionBuilder,expression: String, value:PhiCValue, expected:PhiCType) -> Result<(),PhiCError>{
        if !expected.is(self,builder,value.type_decl.clone()){
            return Err(PhiCError::new(PhiCErrorType::InvalidValue,format!("{} expression requires type '{}', but given value has type '{}'",expression,expected.to_string(),value.type_decl.to_string())));
        }
        Ok(())
    }
    pub fn check_type_unary_operand(&mut self,builder:&mut FunctionBuilder,operation: String, value:PhiCValue, expected:PhiCType) -> Result<(),PhiCError>{
        if !expected.is(self,builder,value.type_decl.clone()){
            return Err(PhiCError::new(PhiCErrorType::InvalidValue,format!("{} operation requires operand type '{}', but given value has type '{}'",operation,expected.to_string(),value.type_decl.to_string())));
        }
        Ok(())
    }
    pub fn check_type_binary_operand_map(&mut self,builder:&mut FunctionBuilder,operation: String, left:PhiCValue, right:PhiCValue, expected:PhiCType) -> Result<(),PhiCError>{
        if left.type_decl != right.type_decl{
            return Err(PhiCError::new(PhiCErrorType::InvalidValue,String::from("Binary operation requires operands of the same type")));
        }
        let 
        Ok(())
    }
    pub fn check_no_return(&self,context:&mut PhiCContext<'a>) -> Result<(),PhiCError>{
        if context.return_type.is_some(){
            return Err(PhiCError::new(
                PhiCErrorType::ParsingError,
                format!("Function '{}' has a return type, but no value was returned",context.name)
            ))
        }
        Ok(())
    }
    pub fn check_no_const_reference(&self,name:&'a str,var_type:PhiCVarType) -> Result<(),PhiCError>{
        match var_type{
            PhiCVarType::Const => {
                Err(PhiCError::new(
                    PhiCErrorType::InvalidIdentifier,
                    format!("Cannot reference constant variable '{}'", name)
                ))
            }
            _ => {
                Ok(())
            }
        }
    }
    pub fn err_unassigned_get(&self,name:&'a str) -> Result<PhiCValue,PhiCError>{
        Err(
            PhiCError::new(
                PhiCErrorType::InvalidValue,
                format!("Cannot get value of unassigned variable '{}'", name)
            )
        )
    }
    pub fn err_const_reassign(&self,name:&'a str) -> Result<(),PhiCError>{
        Err(PhiCError::new(
            PhiCErrorType::InvalidAssignment,
            format!("Cannot reassign constant variable '{}'", name),
        ))
    }
    pub fn err_invalid_dereference(&self,name:&'a str) -> Result<(),PhiCError>{
        Err(PhiCError::new(
            PhiCErrorType::InvalidIdentifier,
            format!("Cannot dereference non reference variable '{}'", name)
        ))
    }
    pub fn err_void_return(&self,context:&mut PhiCContext<'a>) -> Result<(),PhiCError>{
        Err(PhiCError::new(
            PhiCErrorType::ParsingError,
            format!("Function '{}' does not have a return type, but a value was returned",context.name)
        ))
    }
    pub fn err_no_return(&self,context:&mut PhiCContext<'a>) -> Result<(),PhiCError>{
        Err(PhiCError::new(
            PhiCErrorType::ParsingError,
            format!("Function '{}' has a return type, but no value was returned",context.name)
        ))
    }
    pub fn compile_function(&mut self,jit:&mut JITModule,mut func:PhiCFunction<'a>,context_type:PhiCContextType) -> Result<(), PhiCError> {
        let mut ctx = jit.make_context();
        let mut function_builder_ctx: FunctionBuilderContext = FunctionBuilderContext::new();
        let mut sig = Signature::new(jit.isa().default_call_conv());
        let symbol_table = PhiCSymbolTable::new();
        for param in func.parameters.iter() {
            sig.params.push(AbiParam::new(param.type_decl.raw()));
        }
        if let Some(return_type) = func.return_type.clone() {
            sig.returns.push(AbiParam::new(return_type.raw()));
        }
        ctx.func.signature = sig.clone();
        let func_id = jit
            .declare_function(&func.name, Linkage::Export, &sig)
            .unwrap();
        let mut function_builder = FunctionBuilder::new(&mut ctx.func, &mut function_builder_ctx);
        func.id = Some(func_id);
        let entry_block = function_builder.create_block();
        function_builder.append_block_params_for_function_params(entry_block);
        function_builder.switch_to_block(entry_block);
        let block_params = function_builder.block_params(entry_block).to_vec();
        let mut context = PhiCContext::new(func.name,context_type, symbol_table, func.return_type.clone());
        for (value, param) in block_params.iter().zip(func.parameters.iter()) {
            if let Some(default) = param.default.clone() {
                let default_value = default.compile_expr(self,jit,&mut context,&mut function_builder)?;
                if !param.type_decl.is(self,&mut function_builder,default_value.type_decl.clone()){
                    return Err(PhiCError::new(
                        PhiCErrorType::InvalidValue,
                        format!("Cannot assign value of type '{}' to parameter '{}' of type '{}'", default_value.type_decl.to_string(), param.name, param.type_decl.to_string())
                    ));
                }
            }
            let slot = function_builder.create_sized_stack_slot(StackSlotData::new(
                StackSlotKind::ExplicitSlot,
                param.type_decl.raw().bytes(),
                1,
            ));
            function_builder.ins().stack_store(*value,slot,0);
            context.symbols.insert_var(param.name,PhiCVar::new(param.type_decl.clone(), slot, PhiCVarType::Var(true)))?;
        }
        if !func.block.is_terminated() {
            if func.return_type.is_some(){
                self.err_no_return(&mut context)?;
            }
            else {
                let return_stmt = PhiCStmt::Return(None);
                func.block.statements.push(return_stmt);
            }
        }
        println!("{:?}",func.block.statements);
        for stmt in func.block.statements.clone() {
            stmt.compile_stmt(self,jit,&mut context,&mut function_builder)?;
        }
        println!("{:?}",ctx.func.display().to_string());
        jit.define_function(func_id, &mut ctx).unwrap();
        self.namespaces.last_mut().unwrap().functions.insert(func.name, func);
        jit.clear_context(&mut ctx);
        Ok(())
    }
    pub fn compile(&mut self,name: &'a str, members: Vec<PhiCNamespaceMember<'a>>) -> Result<PhiCOutput<'a>, PhiCError> {
        self.namespaces.push(PhiCNamespace::new(name));
        let mut jit = initialize_phi_module();
        for member in members {
            match member {
                PhiCNamespaceMember::Function(function) => {
                    self.compile_function(&mut jit, function, PhiCContextType::Global)?;
                }
            }
        }
        jit.finalize_definitions().unwrap();
        Ok(PhiCOutput::new(self.namespaces.last().unwrap().clone(), jit))
    }
}