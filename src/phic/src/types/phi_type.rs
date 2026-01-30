use cranelift::prelude::{
    FunctionBuilder, InstBuilder, MemFlags, StackSlotData, StackSlotKind, Type, types::{F64, I8, I64}
};

use crate::error::phi_error::{PhiError, PhiErrorType};
use crate::expr::phi_expr::PhiExpr;
use crate::object::phi_sized::PhiSized;
use crate::sym::phi_symbol_table::PhiSymbolTable;
use crate::types::pointer_data::{AddressType, PointerData};
use crate::{compiler::phi_compiler::PhiCompiler, expr::phi_value::PhiValue};

#[derive(Clone, Debug, PartialEq)]
pub enum PhiType {
    Void,
    Unknown,
    Bool,
    Byte,
    Char,
    Int,
    Num,
    Str,

    Ref(PointerData),
    Array(Box<PhiType>),
    Custom(String, Vec<PhiType>),
}
impl PhiType {
    pub fn default(&self) -> Result<Option<PhiExpr>, PhiError> {
        match self {
            PhiType::Void => Ok(None),
            PhiType::Unknown => Ok(None),
            PhiType::Bool => Ok(Some(PhiExpr::Bool(false))),
            PhiType::Char => Ok(Some(PhiExpr::Char(' '))),
            PhiType::Int => Ok(Some(PhiExpr::Int(0))),
            PhiType::Num => Ok(Some(PhiExpr::Num(0.0))),
            PhiType::Str => Ok(Some(PhiExpr::String(String::new()))),
            _ => Err(PhiError::new(
                format!("Type {} does not have a default value", self.to_string()),
                PhiErrorType::InvalidOperation,
            )),
        }
    }
    pub fn size(&self, compiler: &PhiCompiler) -> Result<u32, PhiError> {
        match self {
            PhiType::Void => Ok(0),
            PhiType::Unknown => Ok(8),
            PhiType::Bool => Ok(1),
            PhiType::Byte => Ok(1),
            PhiType::Char => Ok(1),
            PhiType::Int => Ok(8),
            PhiType::Num => Ok(8),
            PhiType::Str => Ok(8),
            PhiType::Ref(_) => Ok(8),
            PhiType::Array(_) => Ok(8),
            PhiType::Custom(class, _) => {
                if compiler.modules.last().unwrap().classes.contains_key(class) {
                    let class = compiler.get_class(class.to_string())?;
                    Ok(class.size(compiler)?)
                } else {
                    Ok(1)
                }
            }
        }
    }
    pub fn to_raw(&self) -> Result<Type, PhiError> {
        match &self {
            PhiType::Void => Ok(I8),

            PhiType::Unknown => Ok(I64),
            PhiType::Bool => Ok(I8),
            PhiType::Byte => Ok(I8),

            PhiType::Char => Ok(I8),
            PhiType::Int => Ok(I64),
            PhiType::Num => Ok(F64),
            PhiType::Str => Ok(I64),
            PhiType::Ref(_) => Ok(I64),
            PhiType::Custom(_, _) => Ok(I64),
            PhiType::Array(_) => Ok(I64),
        }
    }
    pub fn to_string(&self) -> String {
        let type_kind = match &self {
            PhiType::Void => String::from("void"),

            PhiType::Unknown => String::from("unknown"),

            PhiType::Bool => String::from("bool"),
            PhiType::Byte => String::from("byte"),

            PhiType::Char => String::from("char"),
            PhiType::Int => String::from("int"),
            PhiType::Num => String::from("num"),

            PhiType::Str => String::from("str"),
            PhiType::Ref(pointer) => format!("ref {}", pointer.type_.to_string()),
            PhiType::Array(type_) => format!("[]{}", type_.to_string()),
            PhiType::Custom(class, types) => {
                if types.len() == 0 {
                    class.to_string()
                } else {
                    format!(
                        "{}<{}>",
                        class,
                        types
                            .iter()
                            .map(|x| x.to_string())
                            .collect::<Vec<String>>()
                            .join(", ")
                    )
                }
            }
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
                PhiType::Ref(other_ref_type) => {
                    ref_type
                        .type_
                        .is(compiler, symbols, builder, *other_ref_type.type_.clone())
                }
                _ => Ok(false),
            },
            _ => {
                if *self == other {
                    Ok(true)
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
                    .is(compiler, symbols, builder, value.type_decl.clone())
                    .map(|_| value),
            },
        }
    }
    pub fn is_heap(&self) -> bool {
        match &self {
            PhiType::Ref(ptr) => ptr.address_type == AddressType::Heap,
            PhiType::Custom(_, _) => true,
            _ => false,
        }
    }
}
