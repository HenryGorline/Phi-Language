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
            PhiType::Custom(_, _) => {
                match &other {
                    PhiType::Custom(_, _) => {
                        let normalized_self = self.normalize_custom_type();
                        let normalized_other = other.normalize_custom_type();
                        match (&normalized_self, &normalized_other) {
                            (PhiType::Custom(self_name, self_args), PhiType::Custom(other_name, other_args)) => {
                                if self_name != other_name {
                                    return Ok(false);
                                }
                                if self_args.len() != other_args.len() {
                                    return Ok(false);
                                }
                                for (self_arg, other_arg) in self_args.iter().zip(other_args.iter()) {
                                    if !self_arg.is(compiler, symbols, builder, other_arg.clone())? {
                                        return Ok(false);
                                    }
                                }
                                Ok(true)
                            }
                            _ => Ok(false),
                        }
                    }
                    _ => Ok(false),
                }
            },
            _ => {
                println!("{:?}",self);
                println!("{:?}",other);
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
            PhiType::Custom(_, _) => true,
            _ => false,
        }
    }

    fn normalize_custom_type(&self) -> PhiType {
        match self {
            PhiType::Custom(name, type_args) => {
                // If type_args is empty but name contains angle brackets, parse it
                if type_args.is_empty() && name.contains('<') && name.ends_with('>') {
                    let open_bracket = name.find('<').unwrap();
                    let base_name = name[..open_bracket].to_string();
                    let args_str = &name[open_bracket + 1..name.len() - 1];
                    
                    // Parse the type arguments (simple implementation for basic types)
                    if !args_str.is_empty() {
                        let parsed_args = self.parse_type_args(args_str);
                        PhiType::Custom(base_name, parsed_args)
                    } else {
                        PhiType::Custom(base_name, vec![])
                    }
                } else {
                    self.clone()
                }
            }
            _ => self.clone(),
        }
    }

    /// Simple parser for type arguments like "int", "str", etc.
    /// This is a basic implementation - could be enhanced for nested generics
    fn parse_type_args(&self, args_str: &str) -> Vec<PhiType> {
        let args: Vec<&str> = args_str.split(',').map(|s| s.trim()).collect();
        let mut result = Vec::new();
        
        for arg in args {
            let phi_type = match arg {
                "int" => PhiType::Int,
                "num" => PhiType::Num,
                "str" => PhiType::Str,
                "bool" => PhiType::Bool,
                "char" => PhiType::Char,
                "byte" => PhiType::Byte,
                "void" => PhiType::Void,
                _ => {
                    // For unknown types, treat as Custom without args
                    PhiType::Custom(arg.to_string(), vec![])
                }
            };
            result.push(phi_type);
        }
        
        result
    }
}
