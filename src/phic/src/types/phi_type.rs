use cranelift::prelude::{types::{F32, F64, I16, I32, I64, I8}, FunctionBuilder, Type};

use crate::compiler::compiler::PhiCompiler;
use crate::object::phi_object::generic_name_mangle;
use crate::object::phi_sized::PhiSized;
use crate::error::phi_error::{PhiError, PhiErrorType};
use crate::sym::phi_symbol_table::PhiSymbolTable;
use crate::types::pointer_data::{AddressType, PointerData};

#[derive(Clone, Debug, PartialEq)]
pub enum PhiType {
    Void,
    NullRef,
    Any,
    Bool,
    Char,
    Float32,
    Float64,
    Int8,
    Int16,
    Int32,
    Int64,
    Uint8,
    Uint16,
    Uint32,
    Uint64,
    Str,

    Ref(PointerData),
    Array(Box<PhiType>),
    Generic(String),
    Custom(String,Vec<PhiType>),
}
impl PhiType {
    pub fn is_int(&self) -> bool {
        *self == PhiType::Int8 || *self == PhiType::Int16 || *self == PhiType::Int32 || *self == PhiType::Int64 || *self == PhiType::Uint8 || *self == PhiType::Uint16 || *self == PhiType::Uint32 || *self == PhiType::Uint64
    }
    pub fn is_float(&self) -> bool {
        *self == PhiType::Float32 || *self == PhiType::Float64
    }
    pub fn size(&self, compiler: &PhiCompiler) -> Result<u32, PhiError> {
        match &self {
            PhiType::Void => Ok(0),
            PhiType::NullRef => Ok(8),
            PhiType::Any => Ok(8),
            PhiType::Bool => Ok(1),
            PhiType::Char => Ok(1),
            PhiType::Float32 => Ok(4),
            PhiType::Float64 => Ok(8),
            PhiType::Int8 => Ok(1),
            PhiType::Int16 => Ok(2),
            PhiType::Int32 => Ok(4),
            PhiType::Int64 => Ok(8),
            PhiType::Uint8 => Ok(1),
            PhiType::Uint16 => Ok(2),
            PhiType::Uint32 => Ok(4),
            PhiType::Uint64 => Ok(8),
            PhiType::Str => Ok(8),
            PhiType::Ref(_) => Ok(8),
            PhiType::Array(_) => Ok(8),
            PhiType::Custom(class,types) => {
                let generic_name = generic_name_mangle(class.clone(),types.clone());
                if compiler.modules.last().unwrap().classes.contains_key(&generic_name) {
                    let class = compiler.get_class(class.to_string())?;
                    Ok(class.size(compiler)?)
                } else if compiler.modules.last().unwrap().enums.contains_key(&generic_name) {
                    let enum_ = compiler.get_enum(class.to_string())?;
                    Ok(enum_.size(compiler)?)
                } else {
                    Err(PhiError::new(
                        format!("Class '{}' does not exist", class),
                        PhiErrorType::InvalidOperation,
                    ))
                }
            }
            PhiType::Generic(_) => Ok(8),
        }
    }
    pub fn to_raw(&self) -> Result<Type, PhiError> {
        match &self {
            PhiType::Void => Ok(I8),
            PhiType::NullRef => Ok(I64),
            PhiType::Any => Ok(I64),
            PhiType::Bool => Ok(I8),
            PhiType::Char => Ok(I8),
            PhiType::Float32 => Ok(F32),
            PhiType::Float64 => Ok(F64),
            PhiType::Int8 => Ok(I8),
            PhiType::Int16 => Ok(I16),
            PhiType::Int32 => Ok(I32),
            PhiType::Int64 => Ok(I64),
            PhiType::Uint8 => Ok(I8),
            PhiType::Uint16 => Ok(I16),
            PhiType::Uint32 => Ok(I32),
            PhiType::Uint64 => Ok(I64),
            PhiType::Str => Ok(I64),
            PhiType::Ref(_) => Ok(I64),
            PhiType::Custom(_,_) => Ok(I64),
            PhiType::Array(_) => Ok(I64),
            PhiType::Generic(_) => Ok(I64),
        }
    }
    pub fn to_string(&self) -> String {
        let type_kind = match &self {
            PhiType::Void => String::from("void"),
            PhiType::NullRef => String::from("nullref"),
            PhiType::Any => String::from("any"),
            PhiType::Bool => String::from("bool"),
            PhiType::Char => String::from("char"),
            PhiType::Float32 => String::from("float32"),
            PhiType::Float64 => String::from("float64"),
            PhiType::Int8 => String::from("int8"),
            PhiType::Int16 => String::from("int16"),
            PhiType::Int32 => String::from("int32"),
            PhiType::Int64 => String::from("int64"),
            PhiType::Uint8 => String::from("uint8"),
            PhiType::Uint16 => String::from("uint16"),
            PhiType::Uint32 => String::from("uint32"),
            PhiType::Uint64 => String::from("uint64"),
            PhiType::Str => String::from("str"),
            PhiType::Ref(pointer) => format!("ref {}", pointer.type_.to_string()),
            PhiType::Array(type_) => format!("[]{}", type_.to_string()),
            PhiType::Custom(class,types) => generic_name_mangle(class.clone(),types.clone()),
            PhiType::Generic(class) => format!("{}", class),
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
        match &self {
            PhiType::Ref(ref_type) => match &other {
                PhiType::NullRef => Ok(true),
                PhiType::Ref(other_ref_type) => {
                    ref_type
                        .type_
                        .is(compiler, symbols, builder,*other_ref_type.type_.clone())
                }
                _ => Ok(false),
            },
            _ => {
                if *self == other {
                    Ok(true)
                } else {
                    Err(PhiError::new(
                        format!("Type {} is not assignable to type {}", self.to_string(), other.to_string()),
                        PhiErrorType::InvalidOperation,
                    ))
                }
            },
        }
    }
    pub fn is_heap(&self) -> bool {
        match &self {
            PhiType::Ref(ptr) => ptr.address_type == AddressType::Heap,
            PhiType::Custom(_,_) => true,
            _ => false,
        }
    }
}
