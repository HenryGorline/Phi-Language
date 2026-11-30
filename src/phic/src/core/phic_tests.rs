use cranelift::frontend::FunctionBuilder;
use crate::core::ast::phic_expr::PhiCExpr;
use crate::core::error::phic_error::{PhiCError, PhiCErrorType};
use crate::core::function::phic_context::PhiCContext;
use crate::core::phic_compiler::PhiCCompiler;
use crate::core::symbol::phic_var::PhiCVarType;
use crate::core::value::phic_type::PhiCType;
use crate::core::value::phic_value::PhiCValue;

pub struct PhiCTests;

impl PhiCTests{

    pub fn test_type_assign(compiler:&mut PhiCCompiler,builder:&mut FunctionBuilder,type_decl:PhiCType,value:PhiCValue) -> Result<(),PhiCError>{
        if !type_decl.is(compiler, builder, value.type_decl.clone()) {
            return Err(PhiCError::new(PhiCErrorType::InvalidValue, format!("Cannot assign value of type '{}' to variable of type '{}'", value.type_decl.to_string(), type_decl.to_string())))
        }
        Ok(())
    }
    pub fn test_type_property(compiler:&mut PhiCCompiler,builder:&mut FunctionBuilder,type_decl:PhiCType,value:PhiCValue) -> Result<(),PhiCError>{
        if !type_decl.is(compiler, builder, value.type_decl.clone()) {
            return Err(PhiCError::new(PhiCErrorType::InvalidValue, format!("Cannot assign value of type '{}' to property of type '{}'", value.type_decl.to_string(), type_decl.to_string())))
        }
        Ok(())
    }
    pub fn test_type_return<'a>(compiler:&mut PhiCCompiler,builder:&mut FunctionBuilder,context:&mut PhiCContext<'a>,return_type:PhiCType,type_decl:PhiCType) -> Result<(),PhiCError>{
        if !return_type.is(compiler, builder, type_decl.clone()) {
            return Err(PhiCError::new(PhiCErrorType::InvalidValue, format!("Function '{}' has return type '{}', but return value has type '{}'", context.name, return_type.to_string(), type_decl.to_string())));
        }
        Ok(())
    }
    pub fn test_type_expression(compiler:&mut PhiCCompiler,builder:&mut FunctionBuilder,expression: String, value:PhiCValue, expected:PhiCType) -> Result<(),PhiCError>{
        if !expected.is(compiler,builder,value.type_decl.clone()){
            return Err(PhiCError::new(PhiCErrorType::InvalidValue,format!("{} expression requires type '{}', but given value has type '{}'",expression,expected.to_string(),value.type_decl.to_string())));
        }
        Ok(())
    }
    pub fn test_type_array(compiler:&mut PhiCCompiler,builder:&mut FunctionBuilder,type_decl:PhiCType,value:PhiCValue) -> Result<(),PhiCError>{
        if !type_decl.is(compiler,builder,value.type_decl.clone()){
            return Err(PhiCError::new(PhiCErrorType::InvalidValue, format!("Element type '{}' is not assignable to array type '{}'",value.type_decl.to_string(),type_decl.to_string())));
        }
        Ok(())
    }
    pub fn test_type_unary_operand(compiler:&mut PhiCCompiler,builder:&mut FunctionBuilder,operation: String, value:PhiCValue, expected:PhiCType) -> Result<(),PhiCError>{
        if !expected.is(compiler,builder,value.type_decl.clone()){
            return Err(PhiCError::new(PhiCErrorType::InvalidValue,format!("{} operation requires operand type '{}', but given value has type '{}'",operation,expected.to_string(),value.type_decl.to_string())));
        }
        Ok(())
    }
    pub fn test_no_return(context:&mut PhiCContext) -> Result<(), PhiCError> {
        if context.return_type.is_some(){
            return Err(PhiCError::new(
                PhiCErrorType::ParsingError,
                format!("Function '{}' has a return type, but no value was returned",context.name)
            ))
        }
        Ok(())
    }
    pub fn test_no_const_reference(name: &str, var_type:PhiCVarType) -> Result<(), PhiCError> {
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
    pub fn test_array_empty(exprs: Vec<PhiCExpr>) -> Result<(),PhiCError>{
        if exprs.is_empty(){
            return Err(PhiCError::new(PhiCErrorType::InvalidValue,String::from("Cannot initialize array with zero elements.")));
        }
        Ok(())
    }
    pub fn err_unassigned_get(name: &str) -> PhiCError{
        PhiCError::new(
            PhiCErrorType::InvalidValue,
            format!("Cannot get value of unassigned variable '{}'", name)
        )
    }
    pub fn err_const_reassign(name: &str) -> PhiCError{
        PhiCError::new(
            PhiCErrorType::InvalidAssignment,
            format!("Cannot reassign constant variable '{}'", name),
        )
    }
    pub fn err_invalid_index(value:PhiCValue) -> PhiCError{
        PhiCError::new(
            PhiCErrorType::InvalidIdentifier,
            format!("Expected integer index, received index of type '{}'", value.type_decl.to_string())
        )
    }
    pub fn err_invalid_indexing(type_decl:PhiCType) -> PhiCError{
        PhiCError::new(
            PhiCErrorType::InvalidIdentifier,
            format!("Cannot index non array type '{}'", type_decl.to_string())
        )
    }
    pub fn err_invalid_property(type_decl:PhiCType) -> PhiCError{
        PhiCError::new(
            PhiCErrorType::InvalidIdentifier,
            format!("Cannot get property of non class type '{}'", type_decl.to_string())
        )
    }
    pub fn err_invalid_dereference(name: &str) -> PhiCError{
        PhiCError::new(
            PhiCErrorType::InvalidIdentifier,
            format!("Cannot dereference non reference variable '{}'", name)
        )
    }
    pub fn err_void_return(context:&mut PhiCContext) -> PhiCError{
        PhiCError::new(
            PhiCErrorType::ParsingError,
            format!("Function '{}' does not have a return type, but a value was returned",context.name)
        )
    }
    pub fn err_no_return(context:&mut PhiCContext) -> PhiCError{
        PhiCError::new(
            PhiCErrorType::ParsingError,
            format!("Function '{}' has a return type, but no value was returned",context.name)
        )
    }
    pub fn err_unknown_property(name:&str,class:&str) -> PhiCError {
        PhiCError::new(PhiCErrorType::UnknownIdentifier,format!("Property '{}' not found in class '{}'",name,class))
    }
    pub fn err_unknown_variant(name:&str,enum_:&str) -> PhiCError {
        PhiCError::new(PhiCErrorType::UnknownIdentifier,format!("Variant '{}' not found in enum_ '{}'",name,enum_))
    }
}