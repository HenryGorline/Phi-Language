use cranelift::frontend::FunctionBuilder;
use cranelift::prelude::{types, Type};
use cranelift::prelude::types::{F32, F64, I16, I32, I64, I8};
use crate::core::error::phic_error::{PhiCError, PhiCErrorType};
use crate::core::phic_compiler::PhiCCompiler;

#[derive(Clone, Debug, PartialEq,Eq,Hash)]
pub enum PhiCType {
    Bool,
    Char,
    Float32,
    Float64,
    Int32,
    Int64,
    Ref(Box<PhiCType>),
    Array(Box<PhiCType>)
}

impl PhiCType{
    pub fn size(&self, compiler: &mut PhiCCompiler) -> Result<usize,PhiCError>{
        match self {
            PhiCType::Bool => {
                Ok(1)
            }
            PhiCType::Char => {
                Ok(2)
            }
            PhiCType::Float32 | PhiCType::Int32 => {
                Ok(4)
            }
            PhiCType::Float64 | PhiCType::Int64 => {
                Ok(8)
            }
            PhiCType::Ref(_) => {
                Ok(8)
            }
            PhiCType::Array(_) => {
                Ok(8)
            }
        }
    }
    pub fn raw(&self) -> Type{
        match self{
            PhiCType::Bool => {
                I8
            }
            PhiCType::Char => {
                I16
            }
            PhiCType::Float32 => {
                F32
            }
            PhiCType::Float64 => {
                F64
            }
            PhiCType::Int32 => {
                I32
            }
            PhiCType::Int64 => {
                I64
            }
            PhiCType::Ref(_) => {
                I64
            }
            PhiCType::Array(_) => {
                I64
            }
        }
    }
    pub fn is(&self, compiler: &mut PhiCCompiler, builder: &mut FunctionBuilder,other: PhiCType) -> bool {
        match self {
            PhiCType::Ref(inner_left) => {
                if let PhiCType::Ref(inner_right) = other{
                    return inner_left.is(compiler,builder,*inner_right);
                }
                false
            }
            _ => {
                if *self == other{
                    true
                } else {
                    false
                }
            }
        }
    }
    pub fn to_string(&self) -> String {
        match &self {
            PhiCType::Bool => String::from("bool"),
            PhiCType::Char => String::from("char"),
            PhiCType::Float32 => String::from("float32"),
            PhiCType::Float64 => String::from("float64"),
            PhiCType::Int32 => String::from("int32"),
            PhiCType::Int64 => String::from("int64"),
            PhiCType::Ref(inner_type) => format!("&{}", inner_type.to_string()),
            PhiCType::Array(inner_type) => format!("[]{}", inner_type.to_string()),
        }
    }
}