use cranelift::prelude::{
    FunctionBuilder, InstBuilder, MemFlags, StackSlotData, StackSlotKind, Type, types::{F64, I8, I64}
};
use cranelift::prelude::types::{F16, F32, I16, I32};
use crate::error::phi_error::{PhiError, PhiErrorType};
use crate::expr::phi_expr::PhiExpr;
use crate::sym::phi_symbol_table::PhiSymbolTable;
use crate::types::pointer_data::{AddressType, PointerData};
use crate::{compiler::phi_compiler::PhiCompiler, expr::phi_value::PhiValue};

#[derive(Clone, Debug, PartialEq)]
pub enum PhiType {
    Void,
    Bool,
    Char,
    Float16,
    Float32,
    Float64,
    Int8,
    Int16,
    Int32,
    Int64,

    Ref(PointerData)
}
impl PhiType {
    pub fn size(&self, compiler: &PhiCompiler) -> Result<u32, PhiError> {
        match self {
            PhiType::Void => Ok(0),
            PhiType::Bool => Ok(1),
            PhiType::Char => Ok(1),
            PhiType::Float16 => Ok(2),
            PhiType::Float32 => Ok(4),
            PhiType::Float64 => Ok(8),
            PhiType::Int8 => Ok(1),
            PhiType::Int16 => Ok(2),
            PhiType::Int32 => Ok(4),
            PhiType::Int64 => Ok(8),
            PhiType::Ref(_) => Ok(8)
        }
    }
    pub fn to_raw(&self) -> Result<Type, PhiError> {
        match &self {
            PhiType::Void => Ok(I8),

            PhiType::Bool => Ok(I8),
            PhiType::Char => Ok(I8),
            PhiType::Float16 => Ok(F16),
            PhiType::Float32 => Ok(F32),
            PhiType::Float64 => Ok(F64),
            PhiType::Int8 => Ok(I8),
            PhiType::Int16 => Ok(I16),
            PhiType::Int32 => Ok(I32),
            PhiType::Int64 => Ok(I64),

            PhiType::Ref(_) => Ok(I64)
        }
    }
    pub fn to_string(&self) -> String {
        let type_kind = match &self {
            PhiType::Void => String::from("void"),

            PhiType::Bool => String::from("bool"),
            PhiType::Char => String::from("char"),
            PhiType::Float16 => String::from("float16"),
            PhiType::Float32 => String::from("float32"),
            PhiType::Float64 => String::from("float64"),
            PhiType::Int8 => String::from("int8"),
            PhiType::Int16 => String::from("int16"),
            PhiType::Int32 => String::from("int32"),
            PhiType::Int64 => String::from("int64"),

            PhiType::Ref(pointer) => format!("ref {}", pointer.type_.to_string())
        };
        type_kind
    }

    pub fn is(
        &self,
        compiler: &mut PhiCompiler,
        symbols: &mut PhiSymbolTable,
        builder: &mut FunctionBuilder,
        other: PhiType,
    ) -> Result<bool, PhiError> {
        Ok(*self == other)
    }
    pub fn as_(
        &self,
        compiler: &mut PhiCompiler,
        symbols: &mut PhiSymbolTable,
        builder: &mut FunctionBuilder,
        value: PhiValue,
    ) -> Result<PhiValue, PhiError> {
        match self {
            _ => match value.type_decl.clone() {
                _ => self
                    .is(compiler, symbols, builder, value.type_decl.clone())
                    .map(|_| value),
            },
        }
    }
    pub fn is_heap(&self) -> bool {
        match &self {
            PhiType::Ref(ptr) => ptr.address_type == AddressType::Heap,
            _ => false,
        }
    }

}
