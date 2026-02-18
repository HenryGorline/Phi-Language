use crate::compiler::phi_compiler::PhiCompiler;
use crate::error::phi_error::{PhiError, PhiErrorType};
use crate::sym::phi_symbol_table::PhiSymbolTable;
use cranelift::prelude::types::{F32, I16, I32};
use cranelift::prelude::{
    FunctionBuilder, Type,
    types::{F64, I8, I64},
};

#[derive(Clone, Debug, PartialEq)]
pub enum PhiType {
    Void,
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
    Span(Box<PhiType>),
    Class(String,Vec<PhiType>),
    Enum(String),
    Generic(String),
}
impl PhiType {
    pub fn size(&self, compiler: &PhiCompiler) -> Result<u32, PhiError> {
        match self {
            PhiType::Void => Ok(0),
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
            PhiType::Span(_) => Ok(8),
            PhiType::Class(name,vec) => {
                let class_name = if vec.is_empty() { name.clone() } else { format!("{}<{}>", name.clone(), vec.iter().map(|arg| arg.to_string()).collect::<Vec<String>>().join(",")) };
                let class = compiler.get_class(class_name)?;
                Ok(class.size(compiler)?)
            }
            PhiType::Enum(name) => {
                let enum_ = compiler.get_enum(name.clone())?;
                Ok(enum_.size(compiler)?)
            }
            PhiType::Generic(_) => Ok(0),
        }
    }
    pub fn to_raw(&self) -> Result<Type, PhiError> {
        match &self {
            PhiType::Void => Ok(I8),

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
            PhiType::Span(_) => Ok(I64),
            PhiType::Class(_,_) => Ok(I64),
            PhiType::Enum(_) => Ok(I64),
            PhiType::Generic(_) => Ok(I64),
        }
    }
    pub fn to_string(&self) -> String {
        let type_kind = match &self {
            PhiType::Void => String::from("void"),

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
            PhiType::Span(type_) => format!("[&]{}", type_.to_string()),
            PhiType::Class(name, args) => {
                if args.is_empty() {
                    format!("class {}", name)
                } else {
                    let args_str = args
                        .iter()
                        .map(|arg| arg.to_string())
                        .collect::<Vec<String>>()
                        .join(", ");
                    format!("class {}<{}>", name, args_str)
                }
            }
            PhiType::Enum(name) => format!("enum {}", name),
            PhiType::Generic(name) => format!("{}", name),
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
            PhiType::Class(name,types) => {
                match other.clone(){
                    PhiType::Class(other_name,other_types) => {
                        let self_format = if types.is_empty() {
                            name.clone()
                        } else {
                            format!("{}<{}>", name, types.iter().map(|t| t.to_string()).collect::<Vec<String>>().join(", "))
                        };
                        let other_format = if other_types.is_empty() {
                            other_name.clone()
                        } else {
                            format!("{}<{}>", other_name, other_types.iter().map(|t| t.to_string()).collect::<Vec<String>>().join(", "))
                        };

                        if self_format != other_name && other_format != name.clone() {
                            Err(PhiError::new(
                                format!(
                                    "Type {} is not assignable to type {}",
                                    self_format,
                                    other.to_string()
                                ),
                                PhiErrorType::InvalidOperation,
                            ))
                        }
                        else {
                            Ok(())
                        }

                    }
                    _ => {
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
            PhiType::Generic(_) => Ok(()),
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

    pub fn is_heap(&self) -> bool {
        match &self {
            PhiType::Ptr(_) => true,
            _ => false,
        }
    }
}
