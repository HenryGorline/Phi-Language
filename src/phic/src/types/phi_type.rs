use cranelift::prelude::{types::{F32, F64, I16, I32, I64, I8}, FunctionBuilder, Type};

use crate::compiler::phi_compiler::PhiCompiler;
use crate::object::phi_sized::PhiSized;
use crate::error::phi_error::{PhiError, PhiErrorType};
use crate::expr::phi_expr::PhiExpr;
use crate::sym::phi_symbol_table::PhiSymbolTable;
use crate::types::pointer_data::{AddressType, PointerData};

#[derive(Clone, Debug, PartialEq)]
pub enum PhiType {
    Void,
    NullRef,
    Any,
    Bool,
    Char,
    Float,
    Int,
    Str,

    Ref(PointerData),
    Array(Box<PhiType>),
    Generic(String),
    Custom(String),
}
impl PhiType {
    pub fn default(&self) -> Result<Option<PhiExpr>,PhiError>{
        match self{
            PhiType::Void => Ok(None),
            PhiType::Bool => Ok(Some(PhiExpr::Bool(false))),
            PhiType::Char => Ok(Some(PhiExpr::Char(' '))),
            PhiType::Float => Ok(Some(PhiExpr::Float(0.0))),
            PhiType::Int => Ok(Some(PhiExpr::Int(0))),
            PhiType::Str => Ok(Some(PhiExpr::String(String::new()))),
            _ =>{
                Err(PhiError::new(
                    format!("Type {} does not have a default value", self.to_string()),
                    PhiErrorType::InvalidOperation,
                ))
            }
        }
    }
    pub fn size(&self, compiler: &PhiCompiler) -> Result<u32, PhiError> {
        match self {
            PhiType::Void => Ok(0),
            PhiType::NullRef => Ok(8),
            PhiType::Any => Ok(8),
            PhiType::Bool => Ok(1),
            PhiType::Char => Ok(1),
            PhiType::Float => Ok(8),
            PhiType::Int => Ok(8),
            PhiType::Str => Ok(8),
            PhiType::Ref(_) => Ok(8),
            PhiType::Array(_) => Ok(8),
            PhiType::Custom(class) => {
                if compiler.modules.last().unwrap().classes.contains_key(class) {
                    let class = compiler.get_class(class.to_string())?;
                    Ok(class.size(compiler)?)
                } else if compiler.modules.last().unwrap().enums.contains_key(class) {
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
            PhiType::Float => Ok(F64),
            PhiType::Int => Ok(I64),
            PhiType::Str => Ok(I64),
            PhiType::Ref(_) => Ok(I64),
            PhiType::Custom(_) => Ok(I64),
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
            PhiType::Float => String::from("float"),
            PhiType::Int => String::from("int"),
            PhiType::Str => String::from("str"),
            PhiType::Ref(pointer) => format!("ref {}", pointer.type_.to_string()),
            PhiType::Array(type_) => format!("[]{}", type_.to_string()),
            PhiType::Custom(class) => class.clone(),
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
            PhiType::Custom(class) => match &other{
                PhiType::Custom(other_class) => {
                    if class == other_class {
                        Ok(true)
                    } else {
                        let class_def = compiler.get_class(class.to_string())?;
                        if let Some(parent) = &class_def.object.parent {
                            let parent_type = PhiType::Custom(parent.0.clone());
                            parent_type.is(compiler, symbols, builder, other)
                        } else {
                            Ok(false)
                        }
                    }
                }
                _ => Ok(false),
            }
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
            PhiType::Custom(_) => true,
            _ => false,
        }
    }
}
