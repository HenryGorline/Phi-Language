use std::any::Any;
use std::collections::HashMap;
use std::marker::PhantomData;
use cranelift::frontend::FunctionBuilder;
use cranelift::prelude::{FloatCC, InstBuilder, IntCC, MemFlags, Value};
use cranelift::prelude::types::{F32, F64, I16, I32, I64, I8};
use cranelift_jit::JITModule;
use crate::core::error::phic_error::{PhiCError, PhiCErrorType};
use crate::core::function::phic_context::PhiCContext;
use crate::core::phic_compiler::PhiCCompiler;
use crate::core::symbol::phic_var::PhiCVarType;
use crate::core::value::phic_type::PhiCType;
use crate::core::value::phic_value::PhiCValue;

#[derive(Clone,Debug,PartialEq)]
pub enum PhiCExpr<'a>{
    Literal(PhiCLiteralExpr<'a>),
    Qualifier(PhiCQualifierExpr<'a>),
    Callable(PhiCCallableExpr<'a>),
    Unary(PhiCUnaryExpr<'a>),
    Binary(PhiCBinaryExpr<'a>)
}
#[derive(Clone,Debug,PartialEq)]
pub enum PhiCLiteralExpr<'a> {
    Bool(bool),
    Char(char),
    Float32(f32),
    Float64(f64),
    Int32(i32),
    Int64(i64),
    Phantom(PhantomData<&'a ()>)
}
#[derive(Clone,Debug,PartialEq)]
pub enum PhiCQualifierExpr<'a> {
    Variable(&'a str),
    Reference(&'a str),
    Dereference(&'a str)
}
#[derive(Clone,Debug,PartialEq)]
pub enum PhiCCallableExpr<'a> {
    Call(&'a str,Vec<PhiCExpr<'a>>)
}
#[derive(Clone,Debug,PartialEq)]
pub enum PhiCUnaryExpr<'a> {
    Not(Box<PhiCExpr<'a>>)
}
#[derive(Clone,Debug,PartialEq)]
pub enum PhiCBinaryExpr<'a> {
    Add(Box<PhiCExpr<'a>>,Box<PhiCExpr<'a>>),
    Sub(Box<PhiCExpr<'a>>,Box<PhiCExpr<'a>>),
    Mul(Box<PhiCExpr<'a>>,Box<PhiCExpr<'a>>),
    Div(Box<PhiCExpr<'a>>,Box<PhiCExpr<'a>>),
    Mod(Box<PhiCExpr<'a>>,Box<PhiCExpr<'a>>),

    Gt(Box<PhiCExpr<'a>>,Box<PhiCExpr<'a>>),
    Gte(Box<PhiCExpr<'a>>,Box<PhiCExpr<'a>>),
    Lt(Box<PhiCExpr<'a>>,Box<PhiCExpr<'a>>),
    Lte(Box<PhiCExpr<'a>>,Box<PhiCExpr<'a>>),
    Eq(Box<PhiCExpr<'a>>,Box<PhiCExpr<'a>>),
    Neq(Box<PhiCExpr<'a>>,Box<PhiCExpr<'a>>),

    And(Box<PhiCExpr<'a>>,Box<PhiCExpr<'a>>),
    Or(Box<PhiCExpr<'a>>,Box<PhiCExpr<'a>>),
    Xor(Box<PhiCExpr<'a>>,Box<PhiCExpr<'a>>),
    Shl(Box<PhiCExpr<'a>>,Box<PhiCExpr<'a>>),
    Shr(Box<PhiCExpr<'a>>,Box<PhiCExpr<'a>>),

}
impl <'a>PhiCExpr<'a>{
    pub fn compile_expr(&self,compiler:&mut PhiCCompiler<'a>,jit:&mut JITModule,context:&mut PhiCContext<'a>,builder:&mut FunctionBuilder) -> Result<PhiCValue, PhiCError> {
        match self {
            PhiCExpr::Literal(literal) => {
                literal.compile_literal_expr(compiler,jit,context,builder)
            }
            PhiCExpr::Qualifier(qualifier) => {
                qualifier.compile_qualifier_expr(compiler,jit,context,builder)
            }
            PhiCExpr::Callable(callable) => {
                callable.compile_callable_expr(compiler,jit,context,builder)
            }
            PhiCExpr::Unary(unary) => {
                unary.compile_unary_expr(compiler,jit,context,builder)
            }
            PhiCExpr::Binary(binary) => {
                binary.compile_binary_expr(compiler,jit,context,builder)
            }
        }
    }
}
impl <'a> PhiCLiteralExpr<'a> {
    pub fn compile_literal_expr(&self,compiler:&mut PhiCCompiler<'a>,jit:&mut JITModule,context:&mut PhiCContext<'a>,builder:&mut FunctionBuilder) -> Result<PhiCValue, PhiCError> {
        match self {
            PhiCLiteralExpr::Bool(bool) => {
                let ssa = builder.ins().iconst(I8,*bool as i64);
                Ok(PhiCValue::new(ssa,PhiCType::Bool))
            }
            PhiCLiteralExpr::Char(char) => {
                let ssa = builder.ins().iconst(I16,*char as i64);
                Ok(PhiCValue::new(ssa,PhiCType::Char))
            }
            PhiCLiteralExpr::Float32(float) => {
                let ssa = builder.ins().iconst(F32,*float as i64);
                Ok(PhiCValue::new(ssa,PhiCType::Float32))
            }
            PhiCLiteralExpr::Float64(float) => {
                let ssa = builder.ins().iconst(F64,*float as i64);
                Ok(PhiCValue::new(ssa,PhiCType::Float64))
            }
            PhiCLiteralExpr::Int32(int) => {
                let ssa = builder.ins().iconst(I32,*int as i64);
                Ok(PhiCValue::new(ssa,PhiCType::Int32))
            }
            PhiCLiteralExpr::Int64(char) => {
                let ssa = builder.ins().iconst(I64,*char as i64);
                Ok(PhiCValue::new(ssa,PhiCType::Int64))
            }
            PhiCLiteralExpr::Phantom(_) =>{
                Err(PhiCError::new(
                    PhiCErrorType::InvalidValue,
                    "Invalid literal expression".to_string()
                ))
            }
        }
    }
}
impl <'a>PhiCQualifierExpr<'a> {
    pub fn compile_qualifier_expr(&self,compiler:&mut PhiCCompiler<'a>,jit:&mut JITModule,context:&mut PhiCContext<'a>,builder:&mut FunctionBuilder) -> Result<PhiCValue, PhiCError> {
        match self {
            PhiCQualifierExpr::Variable(name) => {
                let var = context.symbols.get_var(name)?.clone();
                match var.var_type{
                    PhiCVarType::Var(false) => {
                        compiler.err_unassigned_get(name)
                    }
                    _ => {
                        match var.type_decl {
                            _ => {
                                let ssa = builder
                                    .ins()
                                    .stack_load(var.type_decl.raw(), var.slot, 0);
                                Ok(PhiCValue::new(ssa, var.type_decl))
                            }
                        }
                    }
                }
            }
            PhiCQualifierExpr::Reference(name) => {
                let var = context.symbols.get_var(name)?.clone();
                compiler.check_no_const_reference(name,var.var_type.clone())?;
                let address = builder.ins().stack_addr(I64, var.slot, 0);
                Ok(PhiCValue::new(address,PhiCType::Ref(Box::new(var.type_decl))))
            }
            PhiCQualifierExpr::Dereference(name) => {
                let var = context.symbols.get_var(name)?.clone();
                match var.type_decl.clone(){
                    PhiCType::Ref(inner_type) => {
                        let address = builder.ins().stack_load(var.type_decl.raw(), var.slot, 0);
                        let value = builder.ins().load(inner_type.raw(), MemFlags::new(), address, 0);
                        Ok(PhiCValue::new(value,*inner_type))
                    }
                    _ => {
                        Err(PhiCError::new(
                            PhiCErrorType::InvalidIdentifier,
                            format!("Cannot dereference non reference variable '{}'", name)
                        ))
                    }
                }
            }
        }
    }
}
impl <'a>PhiCCallableExpr<'a> {
    pub fn compile_callable_expr(&self,compiler:&mut PhiCCompiler<'a>,jit:&mut JITModule,context:&mut PhiCContext<'a>,builder:&mut FunctionBuilder) -> Result<PhiCValue, PhiCError> {
        match self {
            PhiCCallableExpr::Call(string, args) => {
                self.compile_call(compiler,jit,context,builder,string, args.clone())
            }
        }
    }
    pub fn compile_call(&self,compiler:&mut PhiCCompiler<'a>,jit:&mut JITModule,context:&mut PhiCContext<'a>,builder:&mut FunctionBuilder,name: &'a str, args: Vec<PhiCExpr<'a>>) -> Result<PhiCValue, PhiCError> {
        let func = compiler.get_function(name)?;
        let mut arguments = Vec::new();
        if func.parameters.len() < args.len(){
            return Err(PhiCError::new(PhiCErrorType::InvalidValue, format!("Function '{}' has {} parameters, but {} arguments were provided", name, func.parameters.len(), args.len())));
        }
        for (i, param) in func.parameters.iter().enumerate() {
            if let Some(expr) = args.get(i) {
                let value = expr.compile_expr(compiler,jit,context,builder)?;
                if !param.type_decl.is(compiler,builder,value.type_decl.clone()){
                    return Err(PhiCError::new(PhiCErrorType::InvalidValue, format!("Function '{}' parameter '{}' has type '{}', but argument has type '{}'", name, param.name, param.type_decl.to_string(), value.type_decl.to_string())));
                }
                arguments.push(value.value);
            }
            else if let Some(default) = param.default.clone() {
                let value = default.compile_expr(compiler,jit,context,builder)?;
                arguments.push(value.value);
            }
            else {
                return Err(PhiCError::new(PhiCErrorType::InvalidValue, format!("Function '{}' has {} parameters, but {} arguments were provided", name, func.parameters.len(), args.len())));
            }
        }
        let func_ref = context.get_reference(jit,builder,func.clone());
        let call = builder.ins().call(func_ref, &arguments);
        let result = builder.inst_results(call)[0];
        if let Some(return_) = func.return_type {
            Ok(PhiCValue::new(result,return_))
        } else {
            Err(PhiCError::new(PhiCErrorType::InvalidValue, format!("Function '{}' has no return type", name)))
        }
    }
}
impl <'a>PhiCUnaryExpr<'a>{
    pub fn compile_unary_expr(&self,compiler:&mut PhiCCompiler<'a>,jit:&mut JITModule,context:&mut PhiCContext<'a>,builder:&mut FunctionBuilder) -> Result<PhiCValue, PhiCError>{
        match self {
            PhiCUnaryExpr::Not(expr) => {
                let value = expr.compile_expr(compiler,jit,context,builder)?;
                compiler.check_type_unary_operand(builder,String::from("Negation"),value.clone(),PhiCType::Bool)?;
                Ok(PhiCValue::new(builder.ins().bnot(value.value),PhiCType::Bool))

            }
        }
    }
}
impl <'a>PhiCBinaryExpr<'a>{
    pub fn compile_binary_expr(&self,compiler:&mut PhiCCompiler<'a>,jit:&mut JITModule,context:&mut PhiCContext<'a>,builder:&mut FunctionBuilder) -> Result<PhiCValue, PhiCError>{
        match self {
            PhiCBinaryExpr::Add(left,right) => {
                let left_value = left.compile_expr(compiler,jit,context,builder)?;
                let right_value = right.compile_expr(compiler,jit,context,builder)?;
                if left_value.type_decl != right_value.type_decl{
                    return Err(PhiCError::new(PhiCErrorType::InvalidValue, std::string::String::from("Binary operation requires operands of the same type")));
                }
                match left_value.type_decl.clone(){
                    (PhiCType::Int32 | PhiCType::Int64) => {
                        let ssa = builder.ins().iadd(left_value.value,right_value.value);
                        Ok(PhiCValue::new(ssa,left_value.type_decl))
                    }
                    (PhiCType::Float32 | PhiCType::Float64) => {
                        let ssa = builder.ins().fadd(left_value.value,right_value.value);
                        Ok(PhiCValue::new(ssa,left_value.type_decl))
                    }
                    _ => {
                        Err(PhiCError::new(PhiCErrorType::InvalidValue, std::string::String::from("Addition requires operands of types: [int32, int64, float32, float64]")))
                    }
                }
            }
            PhiCBinaryExpr::Sub(left,right) => {
                let left_value = left.compile_expr(compiler,jit,context,builder)?;
                let right_value = right.compile_expr(compiler,jit,context,builder)?;
                if left_value.type_decl != right_value.type_decl{
                    return Err(PhiCError::new(PhiCErrorType::InvalidValue, std::string::String::from("Binary operation requires operands of the same type")));
                }
                match left_value.type_decl.clone(){
                    (PhiCType::Int32 | PhiCType::Int64) => {
                        let ssa = builder.ins().isub(left_value.value,right_value.value);
                        Ok(PhiCValue::new(ssa,left_value.type_decl))
                    }
                    (PhiCType::Float32 | PhiCType::Float64) => {
                        let ssa = builder.ins().fsub(left_value.value,right_value.value);
                        Ok(PhiCValue::new(ssa,left_value.type_decl))
                    }
                    _ => {
                        Err(PhiCError::new(PhiCErrorType::InvalidValue, std::string::String::from("Subtraction requires operands of types: [int32, int64, float32, float64]")))
                    }
                }
            }
            PhiCBinaryExpr::Mul(left,right) => {
                let left_value = left.compile_expr(compiler,jit,context,builder)?;
                let right_value = right.compile_expr(compiler,jit,context,builder)?;
                if left_value.type_decl != right_value.type_decl{
                    return Err(PhiCError::new(PhiCErrorType::InvalidValue, std::string::String::from("Binary operation requires operands of the same type")));
                }
                match left_value.type_decl.clone(){
                    (PhiCType::Int32 | PhiCType::Int64) => {
                        let ssa = builder.ins().imul(left_value.value,right_value.value);
                        Ok(PhiCValue::new(ssa,left_value.type_decl))
                    }
                    (PhiCType::Float32 | PhiCType::Float64) => {
                        let ssa = builder.ins().fmul(left_value.value,right_value.value);
                        Ok(PhiCValue::new(ssa,left_value.type_decl))
                    }
                    _ => {
                        Err(PhiCError::new(PhiCErrorType::InvalidValue, std::string::String::from("Multiplication requires operands of types: [int32, int64, float32, float64]")))
                    }
                }
            }
            PhiCBinaryExpr::Div(left,right) => {
                let left_value = left.compile_expr(compiler,jit,context,builder)?;
                let right_value = right.compile_expr(compiler,jit,context,builder)?;
                if left_value.type_decl != right_value.type_decl{
                    return Err(PhiCError::new(PhiCErrorType::InvalidValue, std::string::String::from("Binary operation requires operands of the same type")));
                }
                match left_value.type_decl.clone(){
                    (PhiCType::Int32 | PhiCType::Int64) => {
                        let ssa = builder.ins().sdiv(left_value.value,right_value.value);
                        Ok(PhiCValue::new(ssa,left_value.type_decl))
                    }
                    (PhiCType::Float32 | PhiCType::Float64) => {
                        let ssa = builder.ins().fdiv(left_value.value,right_value.value);
                        Ok(PhiCValue::new(ssa,left_value.type_decl))
                    }
                    _ => {
                        Err(PhiCError::new(PhiCErrorType::InvalidValue, std::string::String::from("Division requires operands of types: [int32, int64, float32, float64]")))
                    }
                }
            }
            PhiCBinaryExpr::Mod(left,right) => {
                let left_value = left.compile_expr(compiler,jit,context,builder)?;
                let right_value = right.compile_expr(compiler,jit,context,builder)?;
                if left_value.type_decl != right_value.type_decl{
                    return Err(PhiCError::new(PhiCErrorType::InvalidValue, std::string::String::from("Binary operation requires operands of the same type")));
                }
                match left_value.type_decl.clone(){
                    (PhiCType::Int32 | PhiCType::Int64) => {
                        let ssa = builder.ins().srem(left_value.value,right_value.value);
                        Ok(PhiCValue::new(ssa,left_value.type_decl))
                    }
                    _ => {
                        Err(PhiCError::new(PhiCErrorType::InvalidValue, std::string::String::from("Modulo requires operands of types: [int32, int64]")))
                    }
                }
            }
            PhiCBinaryExpr::Gt(left,right) => {
                let left_value = left.compile_expr(compiler,jit,context,builder)?;
                let right_value = right.compile_expr(compiler,jit,context,builder)?;
                if left_value.type_decl != right_value.type_decl{
                    return Err(PhiCError::new(PhiCErrorType::InvalidValue, std::string::String::from("Binary operation requires operands of the same type")));
                }
                match left_value.type_decl.clone(){
                    (PhiCType::Int32 | PhiCType::Int64) => {
                        let ssa = builder.ins().icmp(IntCC::SignedGreaterThan,left_value.value,right_value.value);
                        Ok(PhiCValue::new(ssa,PhiCType::Bool))
                    }
                    (PhiCType::Float32 | PhiCType::Float64) => {
                        let ssa = builder.ins().fcmp(FloatCC::GreaterThan,left_value.value,right_value.value);
                        Ok(PhiCValue::new(ssa,PhiCType::Bool))
                    }
                    _ => {
                        Err(PhiCError::new(PhiCErrorType::InvalidValue, std::string::String::from("Greater than requires operands of types: [int32, int64, float32, float64]")))
                    }
                }
            }
            PhiCBinaryExpr::Gte(left,right) => {
                let left_value = left.compile_expr(compiler,jit,context,builder)?;
                let right_value = right.compile_expr(compiler,jit,context,builder)?;
                if left_value.type_decl != right_value.type_decl{
                    return Err(PhiCError::new(PhiCErrorType::InvalidValue, std::string::String::from("Binary operation requires operands of the same type")));
                }
                match left_value.type_decl.clone(){
                    (PhiCType::Int32 | PhiCType::Int64) => {
                        let ssa = builder.ins().icmp(IntCC::SignedGreaterThanOrEqual,left_value.value,right_value.value);
                        Ok(PhiCValue::new(ssa,PhiCType::Bool))
                    }
                    (PhiCType::Float32 | PhiCType::Float64) => {
                        let ssa = builder.ins().fcmp(FloatCC::GreaterThanOrEqual,left_value.value,right_value.value);
                        Ok(PhiCValue::new(ssa,PhiCType::Bool))
                    }
                    _ => {
                        Err(PhiCError::new(PhiCErrorType::InvalidValue, std::string::String::from("Greater than or equal requires operands of types: [int32, int64, float32, float64]")))
                    }
                }
            }
            PhiCBinaryExpr::Lt(left,right) => {
                let left_value = left.compile_expr(compiler,jit,context,builder)?;
                let right_value = right.compile_expr(compiler,jit,context,builder)?;
                if left_value.type_decl != right_value.type_decl{
                    return Err(PhiCError::new(PhiCErrorType::InvalidValue, std::string::String::from("Binary operation requires operands of the same type")));
                }
                match left_value.type_decl.clone(){
                    (PhiCType::Int32 | PhiCType::Int64) => {
                        let ssa = builder.ins().icmp(IntCC::SignedLessThan,left_value.value,right_value.value);
                        Ok(PhiCValue::new(ssa,PhiCType::Bool))
                    }
                    (PhiCType::Float32 | PhiCType::Float64) => {
                        let ssa = builder.ins().fcmp(FloatCC::LessThan,left_value.value,right_value.value);
                        Ok(PhiCValue::new(ssa,PhiCType::Bool))
                    }
                    _ => {
                        Err(PhiCError::new(PhiCErrorType::InvalidValue, std::string::String::from("Less than requires operands of types: [int32, int64, float32, float64]")))
                    }
                }
            }
            PhiCBinaryExpr::Lte(left,right) => {
                let left_value = left.compile_expr(compiler,jit,context,builder)?;
                let right_value = right.compile_expr(compiler,jit,context,builder)?;
                if left_value.type_decl != right_value.type_decl{
                    return Err(PhiCError::new(PhiCErrorType::InvalidValue, std::string::String::from("Binary operation requires operands of the same type")));
                }
                match left_value.type_decl.clone(){
                    (PhiCType::Int32 | PhiCType::Int64) => {
                        let ssa = builder.ins().icmp(IntCC::SignedLessThanOrEqual,left_value.value,right_value.value);
                        Ok(PhiCValue::new(ssa,PhiCType::Bool))
                    }
                    (PhiCType::Float32 | PhiCType::Float64) => {
                        let ssa = builder.ins().fcmp(FloatCC::LessThanOrEqual,left_value.value,right_value.value);
                        Ok(PhiCValue::new(ssa,PhiCType::Bool))
                    }
                    _ => {
                        Err(PhiCError::new(PhiCErrorType::InvalidValue, std::string::String::from("Less than or equal requires operands of types: [int32, int64, float32, float64]")))
                    }
                }
            }
            PhiCBinaryExpr::Eq(left,right) => {
                let left_value = left.compile_expr(compiler,jit,context,builder)?;
                let right_value = right.compile_expr(compiler,jit,context,builder)?;
                if left_value.type_decl != right_value.type_decl{
                    return Err(PhiCError::new(PhiCErrorType::InvalidValue, std::string::String::from("Binary operation requires operands of the same type")));
                }
                match left_value.type_decl.clone(){
                    (PhiCType::Float32 | PhiCType::Float64) => {
                        let ssa = builder.ins().fcmp(FloatCC::Equal,left_value.value,right_value.value);
                        Ok(PhiCValue::new(ssa,PhiCType::Bool))
                    }
                    _ => {
                        let ssa = builder.ins().icmp(IntCC::Equal,left_value.value,right_value.value);
                        Ok(PhiCValue::new(ssa,PhiCType::Bool))
                    }
                }
            }
            PhiCBinaryExpr::Neq(left,right) => {
                let left_value = left.compile_expr(compiler,jit,context,builder)?;
                let right_value = right.compile_expr(compiler,jit,context,builder)?;
                if left_value.type_decl != right_value.type_decl{
                    return Err(PhiCError::new(PhiCErrorType::InvalidValue, std::string::String::from("Binary operation requires operands of the same type")));
                }
                match left_value.type_decl.clone(){
                    (PhiCType::Float32 | PhiCType::Float64) => {
                        let ssa = builder.ins().fcmp(FloatCC::NotEqual,left_value.value,right_value.value);
                        Ok(PhiCValue::new(ssa,PhiCType::Bool))
                    }
                    _ => {
                        let ssa = builder.ins().icmp(IntCC::NotEqual,left_value.value,right_value.value);
                        Ok(PhiCValue::new(ssa,PhiCType::Bool))
                    }
                }
            }
            PhiCBinaryExpr::And(left,right) => {
                let left_value = left.compile_expr(compiler,jit,context,builder)?;
                let right_value = right.compile_expr(compiler,jit,context,builder)?;
                if left_value.type_decl != right_value.type_decl{
                    return Err(PhiCError::new(PhiCErrorType::InvalidValue, std::string::String::from("Binary operation requires operands of the same type")));
                }
                let ssa = builder.ins().band(left_value.value,right_value.value);
                Ok(PhiCValue::new(ssa,left_value.type_decl))
            }
            PhiCBinaryExpr::Or(left,right) => {
                let left_value = left.compile_expr(compiler,jit,context,builder)?;
                let right_value = right.compile_expr(compiler,jit,context,builder)?;
                if left_value.type_decl != right_value.type_decl{
                    return Err(PhiCError::new(PhiCErrorType::InvalidValue, std::string::String::from("Binary operation requires operands of the same type")));
                }
                let ssa = builder.ins().bor(left_value.value,right_value.value);
                Ok(PhiCValue::new(ssa,left_value.type_decl))
            }
            PhiCBinaryExpr::Xor(left,right) => {
                let left_value = left.compile_expr(compiler,jit,context,builder)?;
                let right_value = right.compile_expr(compiler,jit,context,builder)?;
                if left_value.type_decl != right_value.type_decl{
                    return Err(PhiCError::new(PhiCErrorType::InvalidValue, std::string::String::from("Binary operation requires operands of the same type")));
                }
                let ssa = builder.ins().bxor(left_value.value,right_value.value);
                Ok(PhiCValue::new(ssa,left_value.type_decl))
            }
            PhiCBinaryExpr::Shl(left,right) => {
                let left_value = left.compile_expr(compiler,jit,context,builder)?;
                let right_value = right.compile_expr(compiler,jit,context,builder)?;
                if left_value.type_decl != right_value.type_decl{
                    return Err(PhiCError::new(PhiCErrorType::InvalidValue, std::string::String::from("Binary operation requires operands of the same type")));
                }
                match left_value.type_decl.clone(){
                    (PhiCType::Int32 | PhiCType::Int64) => {
                        let ssa = builder.ins().ishl(left_value.value,right_value.value);
                        Ok(PhiCValue::new(ssa,left_value.type_decl))
                    }
                    _ => {
                        Err(PhiCError::new(PhiCErrorType::InvalidValue, std::string::String::from("Shift requires operands of types: [int32, int64]")))
                    }
                }
            }
            PhiCBinaryExpr::Shr(left,right) => {
                let left_value = left.compile_expr(compiler,jit,context,builder)?;
                let right_value = right.compile_expr(compiler,jit,context,builder)?;
                if left_value.type_decl != right_value.type_decl{
                    return Err(PhiCError::new(PhiCErrorType::InvalidValue, std::string::String::from("Binary operation requires operands of the same type")));
                }
                match left_value.type_decl.clone(){
                    (PhiCType::Int32 | PhiCType::Int64) => {
                        let ssa = builder.ins().sshr(left_value.value,right_value.value);
                        Ok(PhiCValue::new(ssa,left_value.type_decl))
                    }
                    _ => {
                        Err(PhiCError::new(PhiCErrorType::InvalidValue, std::string::String::from("Shift requires operands of types: [int32, int64]")))
                    }
                }
            }
        }
    }
}