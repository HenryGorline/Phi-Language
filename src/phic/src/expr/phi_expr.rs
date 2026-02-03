use crate::compiler::phi_compiler::PhiCompiler;
use crate::error::phi_error::{PhiError, PhiErrorType};
use crate::expr::phi_value::PhiValue;
use crate::stmt::phi_calls::compile_call;
use crate::sym::phi_symbol_table::PhiSymbolTable;
use crate::types::phi_type::PhiType;
use crate::types::pointer_data::{AddressType, PointerData};
use cranelift::frontend::FunctionBuilder;
use cranelift::prelude::types::{I8, I64};
use cranelift::prelude::{FloatCC, InstBuilder, IntCC, MemFlags};
use cranelift_jit::JITModule;

#[derive(Clone, Debug, PartialEq)]
pub enum PhiExpr {
    Bool(bool),
    Byte(i8),
    Char(char),
    Int(i64),
    Num(f64),

    Qualifier(String),
    RefQualifier(String),

    Call(String, Vec<PhiExpr>),
    Add(Box<PhiExpr>, Box<PhiExpr>),
    Sub(Box<PhiExpr>, Box<PhiExpr>),
    Mul(Box<PhiExpr>, Box<PhiExpr>),
    Div(Box<PhiExpr>, Box<PhiExpr>),
    Mod(Box<PhiExpr>, Box<PhiExpr>),

    Min(Box<PhiExpr>, Box<PhiExpr>),
    Max(Box<PhiExpr>, Box<PhiExpr>),

    Gt(Box<PhiExpr>, Box<PhiExpr>),
    Lt(Box<PhiExpr>, Box<PhiExpr>),
    Gte(Box<PhiExpr>, Box<PhiExpr>),
    Lte(Box<PhiExpr>, Box<PhiExpr>),
    Eq(Box<PhiExpr>, Box<PhiExpr>),
    Neq(Box<PhiExpr>, Box<PhiExpr>),

    And(Box<PhiExpr>, Box<PhiExpr>),
    Or(Box<PhiExpr>, Box<PhiExpr>),
    Xor(Box<PhiExpr>, Box<PhiExpr>),
    Shl(Box<PhiExpr>, Box<PhiExpr>),
    Shr(Box<PhiExpr>, Box<PhiExpr>),
    Not(Box<PhiExpr>),

    Select(Box<PhiExpr>, Box<PhiExpr>, Box<PhiExpr>),
}

impl PhiExpr {
    pub fn is_immediate(&self, symbols: &mut PhiSymbolTable) -> bool {
        match self {
            PhiExpr::Bool(_) => true,
            PhiExpr::Byte(_) => true,
            PhiExpr::Char(_) => true,
            PhiExpr::Int(_) => true,
            PhiExpr::Num(_) => true,
            PhiExpr::Qualifier(name) => {
                if let Ok(_) = symbols.get_value(name) {
                    return true;
                }
                false
            }
            _ => false,
        }
    }
    pub fn compile_expr(
        &self,
        compiler: &mut PhiCompiler,
        module: &mut JITModule,
        symbols: &mut PhiSymbolTable,
        return_type: PhiType,
        builder: &mut FunctionBuilder,
    ) -> Result<PhiValue, PhiError> {
        match self {
            PhiExpr::Bool(b) => {
                let ssa = builder.ins().iconst(I8, *b as i64);
                Ok(PhiValue::new(ssa, PhiType::Bool))
            }
            PhiExpr::Byte(b) => {
                let ssa = builder.ins().iconst(I8, *b as i64);
                Ok(PhiValue::new(ssa, PhiType::Byte))
            }
            PhiExpr::Char(c) => {
                let ssa = builder.ins().iconst(I8, *c as i64);
                Ok(PhiValue::new(ssa, PhiType::Char))
            }
            PhiExpr::Int(i) => {
                let ssa = builder.ins().iconst(I64, *i);
                Ok(PhiValue::new(ssa, PhiType::Int))
            }
            PhiExpr::Num(f) => {
                let ssa = builder.ins().f64const(*f);
                Ok(PhiValue::new(ssa, PhiType::Num))
            }
            PhiExpr::Qualifier(name) => {
                if symbols.has_value(name) {
                    let var = symbols.get_value(name)?.clone();
                    let value = var.compile_expr(compiler, module, symbols, return_type, builder)?;
                    Ok(value)
                } else {
                    let var = symbols.get_var(name)?.clone();
                    match var.type_decl.clone() {
                        PhiType::Ref(ptr_data) => {
                            let ssa = builder.ins().stack_load(I64, var.slot, 0);
                            let loaded = builder.ins().load(
                                ptr_data.type_.to_raw()?,
                                MemFlags::new(),
                                ssa,
                                0,
                            );
                            Ok(PhiValue::new(loaded, *ptr_data.type_))
                        }
                        _ => {
                            let ssa =
                                builder
                                    .ins()
                                    .stack_load(var.type_decl.to_raw()?, var.slot, 0);
                            Ok(PhiValue::new(ssa, var.type_decl))
                        }
                    }
                }
            }
            PhiExpr::RefQualifier(name) => {
                let var = symbols.get_var(name)?.clone();
                let addr = builder.ins().stack_addr(I64, var.slot, 0);
                Ok(PhiValue::new(
                    addr,
                    PhiType::Ref(PointerData::new(
                        Box::new(var.type_decl.clone()),
                        AddressType::Stack,
                    )),
                ))
            }
            PhiExpr::Call(name, args) => compile_call(
                compiler,
                module,
                symbols,
                builder,
                name.clone(),
                args.clone(),
            ),
            PhiExpr::Add(left, right) => {
                let left_value =
                    left.compile_expr(compiler, module, symbols, return_type.clone(), builder)?;
                let right_value =
                    right.compile_expr(compiler, module, symbols, return_type.clone(), builder)?;
                match (left_value.type_decl.clone(), right_value.type_decl.clone()) {
                    (PhiType::Int | PhiType::Byte, PhiType::Int | PhiType::Byte) => {
                        let ssa = builder.ins().iadd(left_value.value, right_value.value);
                        Ok(PhiValue::new(ssa, left_value.type_decl.clone()))
                    }
                    (PhiType::Num, PhiType::Num) => {
                        let ssa = builder.ins().fadd(left_value.value, right_value.value);
                        Ok(PhiValue::new(ssa, left_value.type_decl.clone()))
                    }
                    _ => Err(PhiError::new(
                        format!(
                            "Invalid types for addition: '{}', '{}'",
                            left_value.type_decl.to_string(),
                            right_value.type_decl.to_string()
                        ),
                        PhiErrorType::InvalidOperation,
                    )),
                }
            }
            PhiExpr::Sub(left, right) => {
                let left_value =
                    left.compile_expr(compiler, module, symbols, return_type.clone(), builder)?;
                let right_value =
                    right.compile_expr(compiler, module, symbols, return_type.clone(), builder)?;
                match (left_value.type_decl.clone(), right_value.type_decl.clone()) {
                    (PhiType::Int | PhiType::Byte, PhiType::Int | PhiType::Byte) => {
                        let ssa = builder.ins().isub(left_value.value, right_value.value);
                        Ok(PhiValue::new(ssa, left_value.type_decl.clone()))
                    }
                    (PhiType::Num, PhiType::Num) => {
                        let ssa = builder.ins().fsub(left_value.value, right_value.value);
                        Ok(PhiValue::new(ssa, left_value.type_decl.clone()))
                    }
                    _ => Err(PhiError::new(
                        format!(
                            "Invalid types for subtraction: '{}', '{}'",
                            left_value.type_decl.to_string(),
                            right_value.type_decl.to_string()
                        ),
                        PhiErrorType::InvalidOperation,
                    )),
                }
            }
            PhiExpr::Mul(left, right) => {
                let left_value =
                    left.compile_expr(compiler, module, symbols, return_type.clone(), builder)?;
                let right_value =
                    right.compile_expr(compiler, module, symbols, return_type.clone(), builder)?;
                match (left_value.type_decl.clone(), right_value.type_decl.clone()) {
                    (PhiType::Int | PhiType::Byte, PhiType::Int | PhiType::Byte) => {
                        let ssa = builder.ins().imul(left_value.value, right_value.value);
                        Ok(PhiValue::new(ssa, left_value.type_decl.clone()))
                    }
                    (PhiType::Num, PhiType::Num) => {
                        let ssa = builder.ins().fmul(left_value.value, right_value.value);
                        Ok(PhiValue::new(ssa, left_value.type_decl.clone()))
                    }
                    _ => Err(PhiError::new(
                        format!(
                            "Invalid types for multiplication: '{}', '{}'",
                            left_value.type_decl.to_string(),
                            right_value.type_decl.to_string()
                        ),
                        PhiErrorType::InvalidOperation,
                    )),
                }
            }
            PhiExpr::Div(left, right) => {
                let left_value =
                    left.compile_expr(compiler, module, symbols, return_type.clone(), builder)?;
                let right_value =
                    right.compile_expr(compiler, module, symbols, return_type.clone(), builder)?;
                match (left_value.type_decl.clone(), right_value.type_decl.clone()) {
                    (PhiType::Int | PhiType::Byte, PhiType::Int | PhiType::Byte) => {
                        let ssa = builder.ins().sdiv(left_value.value, right_value.value);
                        Ok(PhiValue::new(ssa, left_value.type_decl.clone()))
                    }
                    (PhiType::Num, PhiType::Num) => {
                        let ssa = builder.ins().fdiv(left_value.value, right_value.value);
                        Ok(PhiValue::new(ssa, left_value.type_decl.clone()))
                    }
                    _ => Err(PhiError::new(
                        format!(
                            "Invalid types for division: '{}', '{}'",
                            left_value.type_decl.to_string(),
                            right_value.type_decl.to_string()
                        ),
                        PhiErrorType::InvalidOperation,
                    )),
                }
            }
            PhiExpr::Mod(left, right) => {
                let left_value =
                    left.compile_expr(compiler, module, symbols, return_type.clone(), builder)?;
                let right_value =
                    right.compile_expr(compiler, module, symbols, return_type.clone(), builder)?;
                match (left_value.type_decl.clone(), right_value.type_decl.clone()) {
                    (PhiType::Int | PhiType::Byte, PhiType::Int | PhiType::Byte) => {
                        let ssa = builder.ins().srem(left_value.value, right_value.value);
                        Ok(PhiValue::new(ssa, left_value.type_decl.clone()))
                    }
                    _ => Err(PhiError::new(
                        format!(
                            "Invalid types for modulus: '{}', '{}'",
                            left_value.type_decl.to_string(),
                            right_value.type_decl.to_string()
                        ),
                        PhiErrorType::InvalidOperation,
                    )),
                }
            }
            PhiExpr::Min(left, right) => {
                let left_value =
                    left.compile_expr(compiler, module, symbols, return_type.clone(), builder)?;
                let right_value =
                    right.compile_expr(compiler, module, symbols, return_type.clone(), builder)?;
                match (left_value.type_decl.clone(), right_value.type_decl.clone()) {
                    (PhiType::Int | PhiType::Byte, PhiType::Int | PhiType::Byte) => {
                        let ssa = builder.ins().smin(left_value.value, right_value.value);
                        Ok(PhiValue::new(ssa, left_value.type_decl.clone()))
                    }
                    (PhiType::Num, PhiType::Num) => {
                        let ssa = builder.ins().fmin(left_value.value, right_value.value);
                        Ok(PhiValue::new(ssa, left_value.type_decl.clone()))
                    }
                    _ => Err(PhiError::new(
                        format!(
                            "Invalid types for minimum: '{}', '{}'",
                            left_value.type_decl.to_string(),
                            right_value.type_decl.to_string()
                        ),
                        PhiErrorType::InvalidOperation,
                    )),
                }
            }
            PhiExpr::Max(left, right) => {
                let left_value =
                    left.compile_expr(compiler, module, symbols, return_type.clone(), builder)?;
                let right_value =
                    right.compile_expr(compiler, module, symbols, return_type.clone(), builder)?;
                match (left_value.type_decl.clone(), right_value.type_decl.clone()) {
                    (PhiType::Int | PhiType::Byte, PhiType::Int | PhiType::Byte) => {
                        let ssa = builder.ins().smax(left_value.value, right_value.value);
                        Ok(PhiValue::new(ssa, left_value.type_decl.clone()))
                    }
                    (PhiType::Num, PhiType::Num) => {
                        let ssa = builder.ins().fmax(left_value.value, right_value.value);
                        Ok(PhiValue::new(ssa, left_value.type_decl.clone()))
                    }
                    _ => Err(PhiError::new(
                        format!(
                            "Invalid types for minimum: '{}', '{}'",
                            left_value.type_decl.to_string(),
                            right_value.type_decl.to_string()
                        ),
                        PhiErrorType::InvalidOperation,
                    )),
                }
            }
            PhiExpr::Gt(left, right) => {
                let left_value =
                    left.compile_expr(compiler, module, symbols, return_type.clone(), builder)?;
                let right_value =
                    right.compile_expr(compiler, module, symbols, return_type.clone(), builder)?;
                match (left_value.type_decl.clone(), right_value.type_decl.clone()) {
                    (PhiType::Int | PhiType::Byte, PhiType::Int | PhiType::Byte) => {
                        let ssa = builder.ins().icmp(
                            IntCC::SignedGreaterThan,
                            left_value.value,
                            right_value.value,
                        );
                        Ok(PhiValue::new(ssa, PhiType::Bool))
                    }
                    (PhiType::Num, PhiType::Num) => {
                        let ssa = builder.ins().fcmp(
                            FloatCC::GreaterThan,
                            left_value.value,
                            right_value.value,
                        );
                        Ok(PhiValue::new(ssa, PhiType::Bool))
                    }
                    _ => Err(PhiError::new(
                        format!(
                            "Invalid types for greater than: '{}', '{}'",
                            left_value.type_decl.to_string(),
                            right_value.type_decl.to_string()
                        ),
                        PhiErrorType::InvalidOperation,
                    )),
                }
            }
            PhiExpr::Lt(left, right) => {
                let left_value =
                    left.compile_expr(compiler, module, symbols, return_type.clone(), builder)?;
                let right_value =
                    right.compile_expr(compiler, module, symbols, return_type.clone(), builder)?;
                match (left_value.type_decl.clone(), right_value.type_decl.clone()) {
                    (PhiType::Int | PhiType::Byte, PhiType::Int | PhiType::Byte) => {
                        let ssa = builder.ins().icmp(
                            IntCC::SignedLessThan,
                            left_value.value,
                            right_value.value,
                        );
                        Ok(PhiValue::new(ssa, PhiType::Bool))
                    }
                    (PhiType::Num, PhiType::Num) => {
                        let ssa = builder.ins().fcmp(
                            FloatCC::LessThan,
                            left_value.value,
                            right_value.value,
                        );
                        Ok(PhiValue::new(ssa, PhiType::Bool))
                    }
                    _ => Err(PhiError::new(
                        format!(
                            "Invalid types for less than: '{}', '{}'",
                            left_value.type_decl.to_string(),
                            right_value.type_decl.to_string()
                        ),
                        PhiErrorType::InvalidOperation,
                    )),
                }
            }
            PhiExpr::Gte(left, right) => {
                let left_value =
                    left.compile_expr(compiler, module, symbols, return_type.clone(), builder)?;
                let right_value =
                    right.compile_expr(compiler, module, symbols, return_type.clone(), builder)?;
                match (left_value.type_decl.clone(), right_value.type_decl.clone()) {
                    (PhiType::Int | PhiType::Byte, PhiType::Int | PhiType::Byte) => {
                        let ssa = builder.ins().icmp(
                            IntCC::SignedGreaterThanOrEqual,
                            left_value.value,
                            right_value.value,
                        );
                        Ok(PhiValue::new(ssa, PhiType::Bool))
                    }
                    (PhiType::Num, PhiType::Num) => {
                        let ssa = builder.ins().fcmp(
                            FloatCC::GreaterThanOrEqual,
                            left_value.value,
                            right_value.value,
                        );
                        Ok(PhiValue::new(ssa, PhiType::Bool))
                    }
                    _ => Err(PhiError::new(
                        format!(
                            "Invalid types for greater than or equal: '{}', '{}'",
                            left_value.type_decl.to_string(),
                            right_value.type_decl.to_string()
                        ),
                        PhiErrorType::InvalidOperation,
                    )),
                }
            }
            PhiExpr::Lte(left, right) => {
                let left_value =
                    left.compile_expr(compiler, module, symbols, return_type.clone(), builder)?;
                let right_value =
                    right.compile_expr(compiler, module, symbols, return_type.clone(), builder)?;
                match (left_value.type_decl.clone(), right_value.type_decl.clone()) {
                    (PhiType::Int | PhiType::Byte, PhiType::Int | PhiType::Byte) => {
                        let ssa = builder.ins().icmp(
                            IntCC::SignedLessThanOrEqual,
                            left_value.value,
                            right_value.value,
                        );
                        Ok(PhiValue::new(ssa, PhiType::Bool))
                    }
                    (PhiType::Num, PhiType::Num) => {
                        let ssa = builder.ins().fcmp(
                            FloatCC::LessThanOrEqual,
                            left_value.value,
                            right_value.value,
                        );
                        Ok(PhiValue::new(ssa, PhiType::Bool))
                    }
                    _ => Err(PhiError::new(
                        format!(
                            "Invalid types for less than or equal: '{}', '{}'",
                            left_value.type_decl.to_string(),
                            right_value.type_decl.to_string()
                        ),
                        PhiErrorType::InvalidOperation,
                    )),
                }
            }
            PhiExpr::Eq(left, right) => {
                let left_value =
                    left.compile_expr(compiler, module, symbols, return_type.clone(), builder)?;
                let right_value =
                    right.compile_expr(compiler, module, symbols, return_type.clone(), builder)?;
                if !left_value.type_decl.is(
                    compiler,
                    symbols,
                    builder,
                    right_value.type_decl.clone(),
                )? {
                    return Err(PhiError::new(
                        format!(
                            "Invalid types for equal: '{}', '{}'",
                            left_value.type_decl.to_string(),
                            right_value.type_decl.to_string()
                        ),
                        PhiErrorType::InvalidOperation,
                    ));
                }
                let ssa = builder
                    .ins()
                    .icmp(IntCC::Equal, left_value.value, right_value.value);
                Ok(PhiValue::new(ssa, PhiType::Bool))
            }
            PhiExpr::Neq(left, right) => {
                let left_value =
                    left.compile_expr(compiler, module, symbols, return_type.clone(), builder)?;
                let right_value =
                    right.compile_expr(compiler, module, symbols, return_type.clone(), builder)?;
                if !left_value.type_decl.is(
                    compiler,
                    symbols,
                    builder,
                    right_value.type_decl.clone(),
                )? {
                    return Err(PhiError::new(
                        format!(
                            "Invalid types for not equal: '{}', '{}'",
                            left_value.type_decl.to_string(),
                            right_value.type_decl.to_string()
                        ),
                        PhiErrorType::InvalidOperation,
                    ));
                }
                let ssa = builder
                    .ins()
                    .icmp(IntCC::NotEqual, left_value.value, right_value.value);
                Ok(PhiValue::new(ssa, PhiType::Bool))
            }
            PhiExpr::And(left, right) => {
                let left_value =
                    left.compile_expr(compiler, module, symbols, return_type.clone(), builder)?;
                let right_value =
                    right.compile_expr(compiler, module, symbols, return_type.clone(), builder)?;
                if !left_value.type_decl.is(
                    compiler,
                    symbols,
                    builder,
                    right_value.type_decl.clone(),
                )? {
                    return Err(PhiError::new(
                        "Invalid types for and".to_string(),
                        PhiErrorType::InvalidOperation,
                    ));
                }
                let ssa = builder.ins().band(left_value.value, right_value.value);
                Ok(PhiValue::new(ssa, left_value.type_decl.clone()))
            }
            PhiExpr::Or(left, right) => {
                let left_value =
                    left.compile_expr(compiler, module, symbols, return_type.clone(), builder)?;
                let right_value =
                    right.compile_expr(compiler, module, symbols, return_type.clone(), builder)?;
                if !left_value.type_decl.is(
                    compiler,
                    symbols,
                    builder,
                    right_value.type_decl.clone(),
                )? {
                    return Err(PhiError::new(
                        "Invalid types for or".to_string(),
                        PhiErrorType::InvalidOperation,
                    ));
                }
                let ssa = builder.ins().bor(left_value.value, right_value.value);
                Ok(PhiValue::new(ssa, left_value.type_decl.clone()))
            }
            PhiExpr::Xor(left, right) => {
                let left_value =
                    left.compile_expr(compiler, module, symbols, return_type.clone(), builder)?;
                let right_value =
                    right.compile_expr(compiler, module, symbols, return_type.clone(), builder)?;
                if !left_value.type_decl.is(
                    compiler,
                    symbols,
                    builder,
                    right_value.type_decl.clone(),
                )? {
                    return Err(PhiError::new(
                        "Invalid types for or".to_string(),
                        PhiErrorType::InvalidOperation,
                    ));
                }
                let ssa = builder.ins().bxor(left_value.value, right_value.value);
                Ok(PhiValue::new(ssa, left_value.type_decl.clone()))
            }
            PhiExpr::Shl(left, right) => {
                let left_value =
                    left.compile_expr(compiler, module, symbols, return_type.clone(), builder)?;
                let right_value =
                    right.compile_expr(compiler, module, symbols, return_type.clone(), builder)?;
                if !left_value.type_decl.is(
                    compiler,
                    symbols,
                    builder,
                    right_value.type_decl.clone(),
                )? {
                    return Err(PhiError::new(
                        "Invalid types for or".to_string(),
                        PhiErrorType::InvalidOperation,
                    ));
                }
                let ssa = builder.ins().ishl(left_value.value, right_value.value);
                Ok(PhiValue::new(ssa, left_value.type_decl.clone()))
            }
            PhiExpr::Shr(left, right) => {
                let left_value =
                    left.compile_expr(compiler, module, symbols, return_type.clone(), builder)?;
                let right_value =
                    right.compile_expr(compiler, module, symbols, return_type.clone(), builder)?;
                if !left_value.type_decl.is(
                    compiler,
                    symbols,
                    builder,
                    right_value.type_decl.clone(),
                )? {
                    return Err(PhiError::new(
                        "Invalid types for or".to_string(),
                        PhiErrorType::InvalidOperation,
                    ));
                }
                let ssa = builder.ins().sshr(left_value.value, right_value.value);
                Ok(PhiValue::new(ssa, left_value.type_decl.clone()))
            }
            PhiExpr::Not(expr) => {
                let value =
                    expr.compile_expr(compiler, module, symbols, return_type.clone(), builder)?;
                let ssa = builder.ins().bnot(value.value);
                Ok(PhiValue::new(ssa, value.type_decl.clone()))
            }
            PhiExpr::Select(cond, left, right) => {
                let value =
                    cond.compile_expr(compiler, module, symbols, return_type.clone(), builder)?;
                let left_value =
                    left.compile_expr(compiler, module, symbols, return_type.clone(), builder)?;
                let right_value =
                    right.compile_expr(compiler, module, symbols, return_type.clone(), builder)?;
                if left_value.type_decl != right_value.type_decl {
                    return Err(PhiError::new(
                        "Invalid types for select".to_string(),
                        PhiErrorType::InvalidOperation,
                    ));
                }
                let ssa = builder
                    .ins()
                    .select(value.value, left_value.value, right_value.value);
                Ok(PhiValue::new(ssa, left_value.type_decl.clone()))
            }
        }
    }
}
