
use cranelift::prelude::types::{F32, F64, I8, I16, I32, I64};
use crate::vm::types::phic_layout::PhiCIRLayout;

#[derive(Clone,Debug,PartialEq)]
pub enum PhiCIRType<'a>{
    Bool,
    Char,
    Float32,
    Float64,
    Int8,
    Int16,
    Int32,
    Int64,

    Ref(Box<PhiCIRType<'a>>,&'a str),
    Ptr(Box<PhiCIRType<'a>>)
}
impl <'a>PhiCIRType<'a>{
    pub fn layout(&self) -> PhiCIRLayout{
        match self {
            PhiCIRType::Bool => PhiCIRLayout::Value(I8),
            PhiCIRType::Char => PhiCIRLayout::Value(I16),
            PhiCIRType::Float32 => PhiCIRLayout::Value(F32),
            PhiCIRType::Float64 => PhiCIRLayout::Value(F64),
            PhiCIRType::Int8 => PhiCIRLayout::Value(I8),
            PhiCIRType::Int16 => PhiCIRLayout::Value(I16),
            PhiCIRType::Int32 => PhiCIRLayout::Value(I32),
            PhiCIRType::Int64 => PhiCIRLayout::Value(I64),
            PhiCIRType::Ref(_,_) => PhiCIRLayout::Ref,

            PhiCIRType::Ptr(_) => PhiCIRLayout::Ref
        }
    }
    pub fn to_string(&self) -> String {
        match self {
            PhiCIRType::Bool => "bool".to_string(),
            PhiCIRType::Char => "char".to_string(),
            PhiCIRType::Float32 => "float32".to_string(),
            PhiCIRType::Float64 => "float64".to_string(),
            PhiCIRType::Int8 => "int8".to_string(),
            PhiCIRType::Int16 => "int16".to_string(),
            PhiCIRType::Int32 => "int32".to_string(),
            PhiCIRType::Int64 => "int64".to_string(),
            PhiCIRType::Ref(t,_) => format!("ref {}",t.to_string()),
            PhiCIRType::Ptr(t) => format!("&{}",t.to_string()),
        }
    }
    pub fn is(&self, other:&PhiCIRType<'a>) -> bool{
        self == other
    }
}
