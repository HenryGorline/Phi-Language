use cranelift::prelude::{
    FunctionBuilder, InstBuilder, MemFlags, StackSlotData, StackSlotKind, Type, types::{F64, I8, I64}
};

use crate::error::phi_error::{PhiError, PhiErrorType};
use crate::expr::phi_expr::PhiExpr;
use crate::sym::phi_symbol_table::PhiSymbolTable;
use crate::types::pointer_data::{AddressType, PointerData};
use crate::{compiler::phi_compiler::PhiCompiler, expr::phi_value::PhiValue};

#[derive(Clone, Debug, PartialEq)]
pub enum PhiType {
    Void,
    Bool,
    Byte,
    Char,
    Int,
    Num,

    Ref(PointerData),
    Ptr(PointerData)
}
impl PhiType {
    pub fn default(&self) -> Result<Option<PhiExpr>, PhiError> {
        match self {
            PhiType::Void => Ok(None),
            PhiType::Bool => Ok(Some(PhiExpr::Bool(false))),
            PhiType::Char => Ok(Some(PhiExpr::Char(' '))),
            PhiType::Int => Ok(Some(PhiExpr::Int(0))),
            PhiType::Num => Ok(Some(PhiExpr::Num(0.0))),
            _ => Err(PhiError::new(
                format!("Type {} does not have a default value", self.to_string()),
                PhiErrorType::InvalidOperation,
            )),
        }
    }
    pub fn size(&self, compiler: &PhiCompiler) -> Result<u32, PhiError> {
        match self {
            PhiType::Void => Ok(0),
            PhiType::Bool => Ok(1),
            PhiType::Byte => Ok(1),
            PhiType::Char => Ok(1),
            PhiType::Int => Ok(8),
            PhiType::Num => Ok(8),
            PhiType::Ref(_) => Ok(8),
            PhiType::Ptr(_) => Ok(8)

        }
    }
    pub fn to_raw(&self) -> Result<Type, PhiError> {
        match &self {
            PhiType::Void => Ok(I8),

            PhiType::Bool => Ok(I8),
            PhiType::Byte => Ok(I8),

            PhiType::Char => Ok(I8),
            PhiType::Int => Ok(I64),
            PhiType::Num => Ok(F64),
            PhiType::Ref(_) => Ok(I64),
            PhiType::Ptr(_) => Ok(I64),
        }
    }
    pub fn to_string(&self) -> String {
        let type_kind = match &self {
            PhiType::Void => String::from("void"),

            PhiType::Bool => String::from("bool"),
            PhiType::Byte => String::from("byte"),

            PhiType::Char => String::from("char"),
            PhiType::Int => String::from("int"),
            PhiType::Num => String::from("num"),

            PhiType::Ref(pointer) => format!("ref {}", pointer.type_.to_string()),
            PhiType::Ptr(pointer) => format!("ptr {}", pointer.type_.to_string()),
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
            PhiType::Ptr(ptr) => ptr.address_type == AddressType::Heap,

            _ => false,
        }
    }

}
