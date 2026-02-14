use cranelift::prelude::{
    FunctionBuilder, InstBuilder, MemFlags, StackSlotData, StackSlotKind, Type, types::{F64, I8, I64}
};
use cranelift::prelude::types::{F32, I16, I32};
use crate::error::phi_error::{PhiError, PhiErrorType};
use crate::sym::phi_symbol_table::PhiSymbolTable;
use crate::{compiler::phi_compiler::PhiCompiler, expr::phi_value::PhiValue};

#[derive(Clone, Debug, PartialEq)]
pub enum PhiType {
    Void,
    Unknown,
    Bool,
    Char,
    Float32,
    Float64,
    Int8,
    Int16,
    Int32,
    Int64,
    Str,

    Ref(Box<PhiType>),
    Ptr(Box<PhiType>),
    Array(Box<PhiType>),
    Class(String),
    Enum(String),
}
impl PhiType {
    pub fn size(&self, compiler: &PhiCompiler) -> Result<u32, PhiError> {
        match self {
            PhiType::Void => Ok(0),
            PhiType::Unknown => Ok(8),
            PhiType::Bool => Ok(1),
            PhiType::Char => Ok(1),
            PhiType::Float32 => Ok(4),
            PhiType::Float64 => Ok(8),
            PhiType::Int8 => Ok(1),
            PhiType::Int16 => Ok(2),
            PhiType::Int32 => Ok(4),
            PhiType::Int64 => Ok(8),
            PhiType::Str => Ok(8),
            PhiType::Ref(_) => Ok(8),
            PhiType::Ptr(_) => Ok(8),
            PhiType::Array(_) => Ok(8),
            PhiType::Class(name) => {
                let class = compiler.get_class(name.clone())?;
                Ok(class.size(compiler)?)
            }
            PhiType::Enum(name) => {
                let enum_ = compiler.get_enum(name.clone())?;
                Ok(enum_.size(compiler)?)
            }
        }
    }
    pub fn to_raw(&self) -> Result<Type, PhiError> {
        match &self {
            PhiType::Void => Ok(I8),

            PhiType::Unknown => Ok(I64),
            PhiType::Bool => Ok(I8),
            PhiType::Char => Ok(I8),
            PhiType::Float32 => Ok(F32),
            PhiType::Float64 => Ok(F64),
            PhiType::Int8 => Ok(I8),
            PhiType::Int16 => Ok(I16),
            PhiType::Int32 => Ok(I32),
            PhiType::Int64 => Ok(I64),
            PhiType::Str => Ok(I64),
            PhiType::Ref(_) => Ok(I64),
            PhiType::Ptr(_) => Ok(I64),
            PhiType::Array(_) => Ok(I64),
            PhiType::Class(_) => Ok(I64),
            PhiType::Enum(_) => Ok(I64),
        }
    }
    pub fn to_string(&self) -> String {
        let type_kind = match &self {
            PhiType::Void => String::from("void"),

            PhiType::Unknown => String::from("unknown"),

            PhiType::Bool => String::from("bool"),

            PhiType::Char => String::from("char"),

            PhiType::Float32 => String::from("float32"),
            PhiType::Float64 => String::from("float64"),

            PhiType::Int8 => String::from("int8"),
            PhiType::Int16 => String::from("int16"),
            PhiType::Int32 => String::from("int32"),
            PhiType::Int64 => String::from("int64"),

            PhiType::Str => String::from("str"),
            PhiType::Ref(pointer) => format!("ref {}", pointer.to_string()),
            PhiType::Ptr(pointer) => format!("&{}", pointer.to_string()),
            PhiType::Array(type_) => format!("[]{}", type_.to_string()),
            PhiType::Class(name) => format!("class {}", name),
            PhiType::Enum(name) => format!("enum {}", name),
        };
        type_kind
    }

    pub fn is_type(
        &self,
        compiler: &mut PhiCompiler,
        symbols: &mut PhiSymbolTable,
        builder: &mut FunctionBuilder,
        other: PhiType,
    ) -> Result<(), PhiError> {
        match &self {
            _ => {
                if *self == other {
                    Ok(())
                } else {
                    Err(PhiError::new(
                        format!(
                            "Type {} is not assignable to type {}",
                            self.to_string(),
                            other.to_string()
                        ),
                        PhiErrorType::InvalidOperation,
                    ))
                }
            }
        }
    }
    pub fn as_(
        &self,
        compiler: &mut PhiCompiler,
        symbols: &mut PhiSymbolTable,
        builder: &mut FunctionBuilder,
        value: PhiValue,
    ) -> Result<PhiValue, PhiError> {
        match self {
            PhiType::Unknown => {
                let slot = builder.create_sized_stack_slot(StackSlotData::new(
                    StackSlotKind::ExplicitSlot,
                    value.type_decl.clone().size(compiler)?,
                    1,
                ));
                builder.ins().stack_store(value.value, slot, 0);
                let addr = builder.ins().stack_addr(I64, slot, 0);
                Ok(PhiValue::new(addr, self.clone()))
            }
            _ => match value.type_decl.clone() {
                PhiType::Unknown => {
                    let ptr = builder.ins().load(self.to_raw()?, MemFlags::new(), value.value, 0);
                    Ok(PhiValue::new(ptr, self.clone()))
                },
                _ => self
                    .is_type(compiler, symbols, builder, value.type_decl.clone())
                    .map(|_| value),
            },
        }
    }
    pub fn is_heap(&self) -> bool {
        match &self {
            PhiType::Ptr(_) => true,
            _ => false,
        }
    }
}
