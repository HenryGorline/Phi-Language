use crate::core::value::data::phic_data_structure::PhiCDataStructure;
use std::any::Any;
use std::collections::HashMap;
use std::fmt::format;
use std::marker::PhantomData;
use cranelift::codegen::ir::Fact::Mem;
use cranelift::codegen::isa::CallConv;
use cranelift::frontend::FunctionBuilder;
use cranelift::prelude::{AbiParam, FloatCC, InstBuilder, IntCC, MemFlags, Signature, StackSlotData, StackSlotKind, Value};
use cranelift::prelude::types::{F32, F64, I16, I32, I64, I8};
use cranelift_jit::JITModule;
use crate::core::ast::phic_parameter::PhiCParameter;
use crate::core::error::phic_error::{PhiCError, PhiCErrorType};
use crate::core::function::phic_context::PhiCContext;
use crate::core::function::phic_function::PhiCFunction;
use crate::core::phic_compiler::PhiCCompiler;
use crate::core::phic_tests::PhiCTests;
use crate::core::symbol::phic_var::{PhiCVar, PhiCVarType};
use crate::core::value::phic_type::PhiCType;
use crate::core::value::phic_value::PhiCValue;

#[derive(Clone,Debug,PartialEq)]
pub enum PhiCExpr<'a>{
    Literal(PhiCLiteralExpr<'a>),
    Qualifier(PhiCQualifierExpr<'a>),
    Callable(PhiCCallableExpr<'a>),
    Unary(PhiCUnaryExpr<'a>),
    Binary(PhiCBinaryExpr<'a>),
    Match(PhiCMatchExpr<'a>),
    Array(PhiCArrayExpr<'a>),
    Object(PhiCObjectExpr<'a>)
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
    Dereference(&'a str),
    Array(Box<PhiCExpr<'a>>,Box<PhiCExpr<'a>>),
    Property(Box<PhiCExpr<'a>>,&'a str),
    Function(&'a str),
}
#[derive(Clone,Debug,PartialEq)]
pub enum PhiCCallableExpr<'a> {
    Call(&'a str,Vec<PhiCExpr<'a>>),
    Method(Box<PhiCExpr<'a>>,&'a str,Vec<PhiCExpr<'a>>)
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
#[derive(Clone,Debug,PartialEq)]
pub struct PhiCMatchExpr<'a> {
    pub variable : &'a str,
    pub case : PhiCMatchCase<'a>
}
#[derive(Clone,Debug,PartialEq)]
pub enum PhiCMatchCase<'a> {
    Is(PhiCType<'a>, Option<&'a str>),
    Class(Vec<(&'a str,PhiCExpr<'a>)>),
    Field(&'a str, Option<&'a str>)
}
#[derive(Clone,Debug,PartialEq)]
pub enum PhiCArrayExpr<'a> {
    Elements(Vec<PhiCExpr<'a>>)
}
#[derive(Clone,Debug,PartialEq)]
pub enum PhiCObjectExpr<'a> {
    Class(&'a str,Vec<PhiCExpr<'a>>),
    Field(&'a str,&'a str,Box<PhiCExpr<'a>>)
}
impl <'a>PhiCExpr<'a>{
    pub fn compile_expr(&self,compiler:&mut PhiCCompiler<'a>,jit:&mut JITModule,context:&mut PhiCContext<'a>,builder:&mut FunctionBuilder) -> Result<PhiCValue<'a>, PhiCError> {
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
            PhiCExpr::Match(match_) => {
                match_.compile_match_expr(compiler,jit,context,builder)
            }
            PhiCExpr::Array(array) => {
                array.compile_array_expr(compiler,jit,context,builder)
            }
            PhiCExpr::Object(object) => {
                object.compile_object_expr(compiler,jit,context,builder)
            }
        }
    }
}
impl <'a> PhiCLiteralExpr<'a> {
    pub fn compile_literal_expr(&self,compiler:&mut PhiCCompiler<'a>,jit:&mut JITModule,context:&mut PhiCContext<'a>,builder:&mut FunctionBuilder) -> Result<PhiCValue<'a>, PhiCError> {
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
    pub fn compile_qualifier_expr(&self,compiler:&mut PhiCCompiler<'a>,jit:&mut JITModule,context:&mut PhiCContext<'a>,builder:&mut FunctionBuilder) -> Result<PhiCValue<'a>, PhiCError> {
        match self {
            PhiCQualifierExpr::Variable(name) => {
                let var = context.symbols.get_var(name)?.clone();
                match var.var_type{
                    PhiCVarType::Var(false) => {
                        Err(
                            PhiCError::new(
                                PhiCErrorType::InvalidValue,
                                format!("Cannot get value of unassigned variable '{}'", name)
                            )
                        )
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
                PhiCTests::test_no_const_reference(name,var.var_type.clone())?;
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
                        Err(PhiCTests::err_invalid_dereference(name))
                    }
                }
            }
            PhiCQualifierExpr::Array(array_expr,index) => {
                let array_value = array_expr.compile_expr(compiler,jit,context,builder)?;
                match array_value.type_decl.clone(){
                    PhiCType::Array(inner_type) => {
                        let value = index.compile_expr(compiler,jit,context,builder)?;
                        match value.type_decl.clone(){
                            PhiCType::Int32 | PhiCType::Int64 => {
                                let size = inner_type.size() as i64;
                                let offset = builder.ins().imul_imm(value.value,size);
                                let offset = builder.ins().sextend(I64,offset);
                                let ptr = builder.ins().iadd(array_value.value,offset);
                                let element = builder.ins().load(inner_type.raw(),MemFlags::new(),ptr,0);
                                Ok(PhiCValue::new(element,*inner_type))
                            },
                            _ => {
                                Err(PhiCTests::err_invalid_index(value))
                            }
                        }
                    }
                    _ => {
                        Err(PhiCTests::err_invalid_indexing(array_value.type_decl))
                    }
                }
            }
            PhiCQualifierExpr::Property(class_expr,property) => {
                let class_value = class_expr.compile_expr(compiler,jit,context,builder)?;
                match class_value.type_decl.clone(){
                    PhiCType::Class(class_name) => {
                        let struct_ = compiler.get_struct(class_name)?;
                        let property = struct_.find(property)?;
                        let loaded = builder.ins().load(property.0.clone().raw(),MemFlags::new(),class_value.value,property.1 as i32);
                        Ok(PhiCValue::new(loaded,property.0))
                    }
                    _ => {
                        Err(PhiCTests::err_invalid_property(class_value.type_decl))
                    }
                }
            }
            PhiCQualifierExpr::Function(name) => {
                let func = compiler.get_function(name)?;
                let func_ref = context.get_reference(jit,builder,func.clone());
                let addr = builder.ins().func_addr(I64,func_ref);
                Ok(PhiCValue::new(addr,PhiCType::Func(func.parameters.iter().map(|x|x.type_decl.clone()).collect(),func.return_type.map(|x|Box::new(x)))))
            }
        }
    }
}
impl <'a>PhiCCallableExpr<'a> {
    pub fn compile_callable_expr(&self,compiler:&mut PhiCCompiler<'a>,jit:&mut JITModule,context:&mut PhiCContext<'a>,builder:&mut FunctionBuilder) -> Result<PhiCValue<'a>, PhiCError> {
        match self {
            PhiCCallableExpr::Call(string, args) => {
                self.compile_call(compiler,jit,context,builder,string,args.clone())
            }
            PhiCCallableExpr::Method(expr,string, args) => {
                let value = expr.compile_expr(compiler,jit,context,builder)?;
                match value.type_decl.clone(){
                    PhiCType::Class(class_name) => {
                        let struct_ = compiler.get_struct(class_name)?;
                        let method = struct_.component.methods.get(string).cloned().ok_or(PhiCError::new(PhiCErrorType::UnknownIdentifier,format!("Method '{}' not found in class '{}'",string,class_name)))?;
                        let mut arguments = vec![*expr.clone()];
                        arguments.extend(args.clone());
                        self.call_function(compiler,jit,context,builder,method.func,arguments)
                    }
                    _ => {
                        Err(PhiCError::new(PhiCErrorType::InvalidValue,format!("Cannot call non lambda variable '{}'",string)))
                    }
                }
            }
        }
    }
    pub fn compile_call(&self,compiler:&mut PhiCCompiler<'a>,jit:&mut JITModule,context:&mut PhiCContext<'a>,builder:&mut FunctionBuilder,string:&'a str,args:Vec<PhiCExpr<'a>>) -> Result<PhiCValue<'a>,PhiCError>{
        let func = compiler.get_function(string);
        if let Ok(func) = func {
            return self.call_function(compiler,jit,context,builder,func,args)
        }
        let var = context.symbols.get_var(string);
        if let Ok(var) = var{
            self.call_lambda(compiler,jit,context,builder,string,var.clone(),args)
        }
        else{
            Err(PhiCError::new(PhiCErrorType::UnknownIdentifier,format!("Function '{}' not found",string)))
        }
    }
    pub fn call_function(&self,compiler:&mut PhiCCompiler<'a>,jit:&mut JITModule,context:&mut PhiCContext<'a>,builder:&mut FunctionBuilder,func:PhiCFunction<'a>,args:Vec<PhiCExpr<'a>>) -> Result<PhiCValue<'a>,PhiCError>{
        let params = func.parameters.clone();
        let arguments = self.get_arguments(compiler, jit, context, builder, func.name, params, args.clone())?;
        let func_ref = context.get_reference(jit, builder, func.clone());
        let call = builder.ins().call(func_ref, &arguments);
        let result = builder.inst_results(call)[0];
        if let Some(return_) = func.return_type {
            Ok(PhiCValue::new(result, return_))
        } else {
            Err(PhiCError::new(PhiCErrorType::InvalidValue, format!("Function '{}' has no return type", func.name)))
        }
    }
    pub fn call_lambda(&self,compiler:&mut PhiCCompiler<'a>,jit:&mut JITModule,context:&mut PhiCContext<'a>,builder:&mut FunctionBuilder,name:&'a str,var:PhiCVar<'a>,args:Vec<PhiCExpr<'a>>) -> Result<PhiCValue<'a>,PhiCError>{
        match var.type_decl.clone() {
            PhiCType::Func(params,return_type) => {
                let value = builder.ins().stack_load(I64,var.slot,0);
                let mut signature = Signature::new(CallConv::WindowsFastcall);
                for param in params.clone() {
                    signature.params.push(AbiParam::new(param.raw()))
                }
                if let Some(return_type) = return_type.clone() {
                    signature.returns.push(AbiParam::new(return_type.raw()))
                }
                let sig_ref = builder.import_signature(signature);
                let arguments = self.get_arguments(compiler, jit, context, builder, name, params.iter().map(|x|PhiCParameter::new("x",x.clone(),false,None)).collect(), args.clone())?;
                let call = builder.ins().call_indirect(sig_ref,value, &arguments);
                let result = builder.inst_results(call)[0];
                if let Some(return_) = return_type {
                    Ok(PhiCValue::new(result,*return_))
                } else {
                    Err(PhiCError::new(PhiCErrorType::InvalidValue, format!("Function '{}' has no return type", name)))
                }
            }
            _ => {
                Err(PhiCError::new(PhiCErrorType::InvalidValue,format!("Cannot call non lambda variable '{}'",name)))
            }
        }
    }
    pub fn get_arguments(&self,compiler:&mut PhiCCompiler<'a>,jit:&mut JITModule,context:&mut PhiCContext<'a>,builder:&mut FunctionBuilder,name:&'a str,parameters:Vec<PhiCParameter<'a>>,args:Vec<PhiCExpr<'a>>) -> Result<Vec<Value>,PhiCError>{
        let mut arguments = Vec::new();
        if parameters.len() < args.len(){
            return Err(PhiCError::new(PhiCErrorType::InvalidValue, format!("Function '{}' has {} parameters, but {} arguments were provided", name, parameters.len(), args.len())));
        }
        for (i, param) in parameters.iter().enumerate() {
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
                return Err(PhiCError::new(PhiCErrorType::InvalidValue, format!("Function '{}' has {} parameters, but {} arguments were provided", name, parameters.len(), args.len())));
            }
        }
        Ok(arguments)
    }
}
impl <'a>PhiCUnaryExpr<'a>{
    pub fn compile_unary_expr(&self,compiler:&mut PhiCCompiler<'a>,jit:&mut JITModule,context:&mut PhiCContext<'a>,builder:&mut FunctionBuilder) -> Result<PhiCValue<'a>, PhiCError>{
        match self {
            PhiCUnaryExpr::Not(expr) => {
                let value = expr.compile_expr(compiler,jit,context,builder)?;
                PhiCTests::test_type_unary_operand(compiler,builder,String::from("Negation"),value.clone(),PhiCType::Bool)?;
                Ok(PhiCValue::new(builder.ins().bnot(value.value),PhiCType::Bool))

            }
        }
    }
}
impl <'a>PhiCBinaryExpr<'a>{
    pub fn compile_binary_expr(&self,compiler:&mut PhiCCompiler<'a>,jit:&mut JITModule,context:&mut PhiCContext<'a>,builder:&mut FunctionBuilder) -> Result<PhiCValue<'a>, PhiCError>{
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
                    return Err(PhiCError::new(PhiCErrorType::InvalidValue, String::from("Binary operation requires operands of the same type")));
                }
                let ssa = builder.ins().band(left_value.value,right_value.value);
                Ok(PhiCValue::new(ssa,left_value.type_decl))
            }
            PhiCBinaryExpr::Or(left,right) => {
                let left_value = left.compile_expr(compiler,jit,context,builder)?;
                let right_value = right.compile_expr(compiler,jit,context,builder)?;
                if left_value.type_decl != right_value.type_decl{
                    return Err(PhiCError::new(PhiCErrorType::InvalidValue, String::from("Binary operation requires operands of the same type")));
                }
                let ssa = builder.ins().bor(left_value.value,right_value.value);
                Ok(PhiCValue::new(ssa,left_value.type_decl))
            }
            PhiCBinaryExpr::Xor(left,right) => {
                let left_value = left.compile_expr(compiler,jit,context,builder)?;
                let right_value = right.compile_expr(compiler,jit,context,builder)?;
                if left_value.type_decl != right_value.type_decl{
                    return Err(PhiCError::new(PhiCErrorType::InvalidValue, String::from("Binary operation requires operands of the same type")));
                }
                let ssa = builder.ins().bxor(left_value.value,right_value.value);
                Ok(PhiCValue::new(ssa,left_value.type_decl))
            }
            PhiCBinaryExpr::Shl(left,right) => {
                let left_value = left.compile_expr(compiler,jit,context,builder)?;
                let right_value = right.compile_expr(compiler,jit,context,builder)?;
                if left_value.type_decl != right_value.type_decl{
                    return Err(PhiCError::new(PhiCErrorType::InvalidValue, String::from("Binary operation requires operands of the same type")));
                }
                match left_value.type_decl.clone(){
                    (PhiCType::Int32 | PhiCType::Int64) => {
                        let ssa = builder.ins().ishl(left_value.value,right_value.value);
                        Ok(PhiCValue::new(ssa,left_value.type_decl))
                    }
                    _ => {
                        Err(PhiCError::new(PhiCErrorType::InvalidValue, String::from("Shift requires operands of types: [int32, int64]")))
                    }
                }
            }
            PhiCBinaryExpr::Shr(left,right) => {
                let left_value = left.compile_expr(compiler,jit,context,builder)?;
                let right_value = right.compile_expr(compiler,jit,context,builder)?;
                if left_value.type_decl != right_value.type_decl{
                    return Err(PhiCError::new(PhiCErrorType::InvalidValue, String::from("Binary operation requires operands of the same type")));
                }
                match left_value.type_decl.clone(){
                    (PhiCType::Int32 | PhiCType::Int64) => {
                        let ssa = builder.ins().sshr(left_value.value,right_value.value);
                        Ok(PhiCValue::new(ssa,left_value.type_decl))
                    }
                    _ => {
                        Err(PhiCError::new(PhiCErrorType::InvalidValue, String::from("Shift requires operands of types: [int32, int64]")))
                    }
                }
            }
        }
    }
}
impl <'a>PhiCMatchExpr<'a> {
    pub fn new(variable : &'a str,case : PhiCMatchCase<'a>) -> PhiCMatchExpr<'a>{
        PhiCMatchExpr{
            variable,
            case
        }
    }
    pub fn compile_match_expr(&self,compiler:&mut PhiCCompiler<'a>,jit:&mut JITModule,context:&mut PhiCContext<'a>,builder:&mut FunctionBuilder) -> Result<PhiCValue<'a>, PhiCError>{
        let var = context.symbols.get_var(self.variable)?;
        let value = builder.ins().stack_load(var.type_decl.raw(),var.slot,0);
        match self.case.clone() {
            PhiCMatchCase::Is(type_decl,_) => {
                let flag = type_decl.is(compiler,builder,var.type_decl.clone());
                let flag = builder.ins().iconst(I8,if flag { 1 } else { 0 });
                Ok(PhiCValue::new(flag,PhiCType::Bool))
            }
            PhiCMatchCase::Class(properties) => {
                let mut flag = builder.ins().iconst(I8,1);
                match var.type_decl.clone(){
                    PhiCType::Class(class_name) => {
                        let class = compiler.get_struct(&class_name)?;
                        for (property_name,arg) in properties{
                            let property = class.find(property_name)?;
                            let arg = arg.compile_expr(compiler,jit,context,builder)?;
                            PhiCTests::test_type_property(compiler,builder,property.0.clone(),arg.clone())?;
                            let loaded = builder.ins().load(property.0.clone().raw(),MemFlags::new(),value,property.1 as i32);
                            let comparison = builder.ins().icmp(IntCC::Equal,loaded,arg.value);
                            flag = builder.ins().band(flag,comparison);

                            let slot = builder.create_sized_stack_slot(StackSlotData::new(
                                StackSlotKind::ExplicitSlot,
                                property.0.size() as u32,
                                0
                            ));
                            builder.ins().stack_store(loaded,slot,0);
                            context.symbols.insert_var(property_name,PhiCVar::new(property.0,slot,PhiCVarType::Var(true)))?;
                        }
                        Ok(PhiCValue::new(flag,PhiCType::Bool))

                    }
                    _ => {
                        Err(PhiCError::new(PhiCErrorType::InvalidValue, String::from("Variant")))
                    }
                }
            }
            PhiCMatchCase::Field(name,pattern) => {
                match var.type_decl.clone(){
                    PhiCType::Field(enum_name) => {
                        let enum_ = compiler.get_enum_(&enum_name)?;
                        let variant = enum_.find(name)?;
                        let variant_index = builder.ins().iconst(I8,variant.1 as i64);
                        let tag_addr = builder.ins().iadd_imm(value,8);
                        let tag = builder.ins().load(I8,MemFlags::new(),tag_addr,0);
                        let flag = builder.ins().icmp(IntCC::Equal, variant_index,tag);
                        if let Some(pattern) = pattern{
                            let pattern_value = builder.ins().load(variant.0.raw(),MemFlags::new(),value,0);
                            let slot = builder.create_sized_stack_slot(StackSlotData::new(
                                StackSlotKind::ExplicitSlot,
                                variant.0.size() as u32,
                                0
                            ));
                            builder.ins().stack_store(pattern_value,slot,0);
                            context.symbols.insert_var(pattern,PhiCVar::new(variant.0,slot,PhiCVarType::Var(true)))?;
                        }
                        Ok(PhiCValue::new(flag,PhiCType::Bool))
                    }
                    _ => {
                        Err(PhiCError::new(PhiCErrorType::InvalidValue, String::from("Variant")))
                    }
                }
            }
        }
    }}
impl <'a>PhiCArrayExpr<'a> {
    pub fn compile_array_expr(&self,compiler:&mut PhiCCompiler<'a>,jit:&mut JITModule,context:&mut PhiCContext<'a>,builder:&mut FunctionBuilder) -> Result<PhiCValue<'a>, PhiCError>{
        match self {
            PhiCArrayExpr::Elements(exprs) => {
                let values = self.array_values(compiler,jit,context,builder,exprs.clone())?;
                let size = self.array_size(compiler,values.clone())?;
                let slot = builder.create_sized_stack_slot(StackSlotData::new(
                    StackSlotKind::ExplicitSlot,
                    size,
                    0
                ));
                let mut offset = 0;
                for value in values.clone(){
                    builder.ins().stack_store(value.value,slot,offset);
                    offset += value.type_decl.size() as i32;
                }
                let address = builder.ins().stack_addr(I64,slot,0);
                Ok(PhiCValue::new(address,PhiCType::Array(Box::new(values[0].type_decl.clone()))))
            }
        }
    }
    pub fn array_values(&self,compiler:&mut PhiCCompiler<'a>,jit:&mut JITModule,context:&mut PhiCContext<'a>,builder:&mut FunctionBuilder, exprs: Vec<PhiCExpr<'a>>) -> Result<Vec<PhiCValue<'a>>,PhiCError>{
        let mut vec = Vec::new();
        if exprs.is_empty(){
            return Err(PhiCError::new(PhiCErrorType::InvalidValue, String::from("Empty array")));
        }
        let first = exprs[0].compile_expr(compiler,jit,context,builder)?;
        vec.push(first.clone());
        for expr in exprs.iter().skip(1){
            let value = expr.compile_expr(compiler,jit,context,builder)?;
            PhiCTests::test_type_array(compiler,builder,first.type_decl.clone(),value.clone())?;
            vec.push(value);
        }
        Ok(vec)
    }
    pub fn array_size(&self,compiler:&mut PhiCCompiler<'a>,values: Vec<PhiCValue>) -> Result<u32,PhiCError>{
        let mut size : usize = 0;
        for value in values{
            size += value.type_decl.size()
        }
        Ok(size as u32)
    }
}
impl <'a>PhiCObjectExpr<'a> {
    pub fn compile_object_expr(&self,compiler:&mut PhiCCompiler<'a>,jit:&mut JITModule,context:&mut PhiCContext<'a>,builder:&mut FunctionBuilder) -> Result<PhiCValue<'a>, PhiCError>{
        match self {
            PhiCObjectExpr::Class(name,args) => {
                let struct_ = compiler.get_struct(name)?;
                Ok(struct_.instantiate(compiler,jit,context,builder,args.clone())?)
            }
            PhiCObjectExpr::Field(name,_,arg) => {
                let enum_ = compiler.get_enum_(name)?;
                Ok(enum_.instantiate(compiler,jit,context,builder,vec![*(arg.clone())])?)

            }
        }
    }

}
