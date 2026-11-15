use std::marker::PhantomData;
use cranelift::frontend::FunctionBuilder;
use cranelift::prelude::{InstBuilder, MemFlags};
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
    Unary(PhiCUnaryExpr<'a>)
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
    Mod(Box<PhiCExpr<'a>>,Box<PhiCExpr<'a>>)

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

            }
            _ =>{
                
            }
        }
    }
}