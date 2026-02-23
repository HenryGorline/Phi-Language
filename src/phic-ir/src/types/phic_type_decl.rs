
use cranelift::prelude::types::{F32, F64, I8, I16, I32, I64};

use crate::types::phic_type_layout::PhiCTypeLayout;
use crate::vm::ir::phic_identifier::PhiCIdentifier;

#[derive(Clone,Debug,PartialEq)]
pub enum PhiCTypeDecl{
    Bool,
    Char,
    Float32,
    Float64,
    Int8,
    Int16,
    Int32,
    Int64,
    Ptr(Box<PhiCTypeDecl>)
}
impl PhiCTypeDecl{
    pub fn layout(&self) -> PhiCTypeLayout{
        match self {
            PhiCTypeDecl::Bool => PhiCTypeLayout::Value(I8),
            PhiCTypeDecl::Char => PhiCTypeLayout::Value(I16),
            PhiCTypeDecl::Float32 => PhiCTypeLayout::Value(F32),
            PhiCTypeDecl::Float64 => PhiCTypeLayout::Value(F64),
            PhiCTypeDecl::Int8 => PhiCTypeLayout::Value(I8),
            PhiCTypeDecl::Int16 => PhiCTypeLayout::Value(I16),
            PhiCTypeDecl::Int32 => PhiCTypeLayout::Value(I32),
            PhiCTypeDecl::Int64 => PhiCTypeLayout::Value(I64),
            PhiCTypeDecl::Ptr(t) => PhiCTypeLayout::Ref
        }
    }
    pub fn to_string(&self) -> String {
        match self {
            PhiCTypeDecl::Bool => "bool".to_string(),
            PhiCTypeDecl::Char => "char".to_string(),
            PhiCTypeDecl::Float32 => "float32".to_string(),
            PhiCTypeDecl::Float64 => "float64".to_string(),
            PhiCTypeDecl::Int8 => "int8".to_string(),
            PhiCTypeDecl::Int16 => "int16".to_string(),
            PhiCTypeDecl::Int32 => "int32".to_string(),
            PhiCTypeDecl::Int64 => "int64".to_string(),
            PhiCTypeDecl::Ptr(t) => format!("&{}",t.to_string()),
        }
    }
}
