use crate::compiler::phi_compiler::PhiCompiler;
use crate::compiler::phi_runtime::{
    call_phi_alloc, call_phi_bounds, call_phi_concat_string, call_phi_len_string,
    call_phi_write_bool, call_phi_write_byte, call_phi_write_char,
    call_phi_write_float, call_phi_write_int,
};
use crate::error::phi_error::{PhiError, PhiErrorType};
use crate::expr::phi_value::PhiValue;
use crate::sym::phi_symbol_table::PhiSymbolTable;
use crate::types::phi_type::PhiType;
use crate::types::pointer_data::{AddressType, PointerData};
use cranelift::frontend::FunctionBuilder;
use cranelift::prelude::types::{I8, I64};
use cranelift::prelude::{
    FloatCC, InstBuilder, IntCC, MemFlags,StackSlotData, StackSlotKind,
};
use cranelift_jit::JITModule;
use cranelift_module::{Module};
use crate::expr::phi_arg::PhiArg;
use crate::sym::phi_var::PhiVar;

#[derive(Clone, Debug, PartialEq)]
pub enum PhiExpr {
    Bool(bool),
    Byte(i8),
    Char(char),
    Int(i64),
    Num(f64),
    String(String),

    As(Box<PhiExpr>, PhiType),
    Write(Box<PhiExpr>),
    Qualifier(String),
    RefQualifier(String),
    DeRefQualifier(String),

    Array(PhiType, Vec<PhiExpr>),
    ArrayEmpty(PhiType, Box<PhiExpr>),
    IndexQualifier(String, Box<PhiExpr>),
    LenQualifier(String),
    Call(String,Vec<PhiArg>),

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
    pub fn compile_string(
        &self,
        compiler: &mut PhiCompiler,
        module: &mut JITModule,
        symbols: &mut PhiSymbolTable,
        return_type: PhiType,
        builder: &mut FunctionBuilder,
        string: String,
    ) -> Result<PhiValue, PhiError> {
        let size = builder.ins().iconst(I64, (string.len() + 1) as i64);
        let ptr = call_phi_alloc(compiler, module, builder, size);
        let mut offset = 0;
        for c in string.chars() {
            let ssa = builder.ins().iconst(I8, c as i64);
            builder.ins().store(MemFlags::new(), ssa, ptr, offset);
            offset += 1;
        }
        let ssa = builder.ins().iconst(I8, 0);
        builder.ins().store(MemFlags::new(), ssa, ptr, offset);
        Ok(PhiValue::new(ptr, PhiType::Str))
    }
    pub fn compile_write(
        &self,
        compiler: &mut PhiCompiler,
        module: &mut JITModule,
        symbols: &mut PhiSymbolTable,
        return_type: PhiType,
        builder: &mut FunctionBuilder,
        expr: Box<PhiExpr>,
    ) -> Result<PhiValue, PhiError> {
        let value = expr.compile_expr(compiler, module, symbols, return_type.clone(), builder)?;
        match value.type_decl.clone() {
            PhiType::Bool => {
                let ptr = call_phi_write_bool(compiler, module, builder, value.value);
                Ok(PhiValue::new(ptr, PhiType::Str))
            }
            PhiType::Byte => {
                let ptr = call_phi_write_byte(compiler, module, builder, value.value);
                Ok(PhiValue::new(ptr, PhiType::Str))
            }
            PhiType::Char => {
                let ptr = call_phi_write_char(compiler, module, builder, value.value);
                Ok(PhiValue::new(ptr, PhiType::Str))
            }

            PhiType::Int => {
                let ptr = call_phi_write_int(compiler, module, builder, value.value);
                Ok(PhiValue::new(ptr, PhiType::Str))
            }
            PhiType::Num => {
                let ptr = call_phi_write_float(compiler, module, builder, value.value);
                Ok(PhiValue::new(ptr, PhiType::Str))
            }
            _ => Err(PhiError::new(
                format!("Cannot write type {}", value.type_decl.to_string()),
                PhiErrorType::InvalidArgument,
            )),
        }
    }

    pub fn compile_call(
        &self,
        compiler: &mut PhiCompiler,
        module: &mut JITModule,
        symbols: &mut PhiSymbolTable,
        builder: &mut FunctionBuilder,
        string: String,
        args: Vec<PhiArg>,
    ) -> Result<PhiValue, PhiError> {
        let func = compiler.get_function(string.clone())?;
        let mut arguments = Vec::new();
        if func.parameters.len() < args.len() {
            return Err(PhiError::new(
                format!(
                    "Function '{}' takes {} arguments, but {} arguments were provided",
                    string,
                    func.parameters.len(),
                    args.len()
                ),
                PhiErrorType::InvalidArgument,
            ));
        }
        for (i, param) in func.parameters.iter().enumerate() {
            if let Some(arg) = args.get(i) {
                match arg{
                    PhiArg::Expr(expr) => {
                        let default_value =
                            expr.compile_expr(compiler, module, symbols, param.type_.clone(), builder)?;
                        let value = param
                            .type_
                            .as_(compiler, symbols, builder, default_value.clone())?;
                        arguments.push(value.value);
                    }
                    PhiArg::Var(name) =>{
                        match param.type_.clone() {
                            PhiType::Ref(ptr_data) =>{
                                let slot = builder.create_sized_stack_slot(StackSlotData::new(
                                    StackSlotKind::ExplicitSlot,
                                    ptr_data.type_.size(compiler)?,
                                    1
                                ));
                                let addr = builder.ins().stack_addr(I64,slot,0);
                                symbols.insert_var(&name,PhiVar::new(*ptr_data.type_,slot,true));
                                arguments.push(addr);
                            }
                            _ =>{
                            }
                        }
                    }
                }
            } else if let Some(default) = &param.default {
                let default_value = default.compile_expr(
                    compiler,
                    module,
                    symbols,
                    param.type_.clone(),
                    builder,
                )?;
                let actual_value =
                    param
                        .type_
                        .as_(compiler, symbols, builder, default_value.clone())?;
                arguments.push(actual_value.value);
            }
            else {
                return Err(PhiError::new(
                    format!(
                        "Function '{}' takes {} arguments, but {} arguments were provided",
                        string,
                        func.parameters.len(),
                        args.len()
                    ),
                    PhiErrorType::InvalidArgument,
                ));
            }
        }
        let id = func.id.unwrap();
        let func_ref = module.declare_func_in_func(id, builder.func);
        let call = builder.ins().call(func_ref, &arguments);
        let ssa = builder.inst_results(call);

        if ssa.len() > 0 {
            Ok(PhiValue::new(ssa[0], func.return_type.clone()))
        } else {
            Ok(PhiValue::new(builder.ins().iconst(I64, 0), PhiType::Void))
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
            PhiExpr::String(string) => self.compile_string(
                compiler,
                module,
                symbols,
                return_type,
                builder,
                string.clone(),
            ),
            PhiExpr::As(expr, type_) => {
                let value =
                    expr.compile_expr(compiler, module, symbols, return_type.clone(), builder)?;
                let new_value = type_.as_(compiler, symbols, builder, value.clone())?;
                Ok(new_value)
            }
            PhiExpr::Write(expr) => self.compile_write(
                compiler,
                module,
                symbols,
                return_type,
                builder,
                expr.clone(),
            ),
            PhiExpr::Qualifier(string) => {
                let var = symbols.get_var(string)?.clone();
                let ssa = builder
                    .ins()
                    .stack_load(var.type_decl.to_raw()?, var.slot, 0);
                Ok(PhiValue::new(ssa, var.type_decl.clone()))
            }
            PhiExpr::RefQualifier(string) => {
                let var = symbols.get_var(string)?;
                let ssa = builder.ins().stack_addr(I64, var.slot, 0);
                Ok(PhiValue::new(
                    ssa,
                    PhiType::Ref(PointerData::new(
                        Box::new(var.type_decl.clone()),
                        AddressType::Stack,
                    )),
                ))
            }
            PhiExpr::DeRefQualifier(string) => {
                let var = symbols.get_var(string)?;
                match var.type_decl.clone() {
                    PhiType::Ref(ref_type) => {
                        let ssa = builder.ins().stack_load(I64, var.slot, 0);
                        let load =
                            builder
                                .ins()
                                .load(ref_type.type_.to_raw()?, MemFlags::new(), ssa, 0);
                        Ok(PhiValue::new(load, *ref_type.type_))
                    }
                    _ => Err(PhiError::new(
                        format!("Cannot dereference non-reference variable '{}'", string),
                        PhiErrorType::InvalidOperation,
                    )),
                }
            }
            PhiExpr::Array(type_, exprs) => {
                let size = type_.size(compiler)? * exprs.len() as u32;
                let size = builder.ins().iconst(I64, size as i64);
                let ptr = call_phi_alloc(compiler, module, builder, size);
                let mut offset = 0;
                for value in exprs.iter() {
                    let value = value.compile_expr(
                        compiler,
                        module,
                        symbols,
                        return_type.clone(),
                        builder,
                    )?;
                    type_.is_type(compiler, symbols, builder, value.type_decl.clone())?;
                    builder
                        .ins()
                        .store(MemFlags::new(), value.clone().value, ptr, offset);
                    offset += value.type_decl.size(compiler)? as i32;
                }
                let array_slot = builder.create_sized_stack_slot(StackSlotData::new(
                    StackSlotKind::ExplicitSlot,
                    16,
                    1,
                ));
                builder.ins().stack_store(ptr, array_slot, 0);
                let size = builder.ins().iconst(I64, exprs.len() as i64);
                builder.ins().stack_store(size, array_slot, 8);
                let ssa = builder.ins().stack_addr(I64, array_slot, 0);
                Ok(PhiValue::new(ssa, PhiType::Array(Box::new(type_.clone()))))
            }
            PhiExpr::ArrayEmpty(type_, size) => {
                let size = size.compile_expr(compiler, module, symbols, return_type, builder)?;
                let size_value = builder
                    .ins()
                    .imul_imm(size.value, type_.size(compiler)? as i64);
                let ptr = call_phi_alloc(compiler, module, builder, size_value);
                let array_slot = builder.create_sized_stack_slot(StackSlotData::new(
                    StackSlotKind::ExplicitSlot,
                    16,
                    1,
                ));
                builder.ins().stack_store(ptr, array_slot, 0);
                builder.ins().stack_store(size.value, array_slot, 8);
                let ssa = builder.ins().stack_addr(I64, array_slot, 0);
                Ok(PhiValue::new(ssa, PhiType::Array(Box::new(type_.clone()))))
            }
            PhiExpr::IndexQualifier(string, index) => {
                let var = symbols.get_var(string)?.clone();
                let index =
                    index.compile_expr(compiler, module, symbols, return_type.clone(), builder)?;
                match var.type_decl.clone() {
                    PhiType::Str => {
                        let ptr = builder.ins().stack_load(I64, var.slot, 0);
                        let addr = builder.ins().iadd(ptr, index.value);
                        let load = builder.ins().load(I8, MemFlags::new(), addr, 0);
                        Ok(PhiValue::new(load, PhiType::Char))
                    }
                    PhiType::Array(type_) => {
                        let array = builder.ins().stack_load(I64, var.slot, 0);
                        let ptr = builder.ins().load(I64, MemFlags::new(), array, 0);
                        let size = builder.ins().load(I64, MemFlags::new(), array, 8);
                        call_phi_bounds(compiler, module, builder, index.value, size);
                        let offset = builder
                            .ins()
                            .imul_imm(index.value, type_.size(compiler)? as i64);
                        let addr = builder.ins().iadd(ptr, offset);
                        let load = builder
                            .ins()
                            .load(type_.to_raw()?, MemFlags::new(), addr, 0);
                        Ok(PhiValue::new(load, *type_))
                    }
                    _ => Err(PhiError::new(
                        format!("Cannot index non-array or string variable '{}'", string),
                        PhiErrorType::InvalidOperation,
                    )),
                }
            }
            PhiExpr::LenQualifier(string) => {
                let var = symbols.get_var(string)?.clone();
                match var.type_decl.clone() {
                    PhiType::Array(_) => {
                        let array = builder.ins().stack_load(I64, var.slot, 0);
                        let size = builder.ins().load(I64, MemFlags::new(), array, 8);
                        Ok(PhiValue::new(size, PhiType::Int))
                    }
                    PhiType::Str => {
                        let array = builder.ins().stack_load(I64, var.slot, 0);
                        let len = call_phi_len_string(compiler, module, builder, array);
                        Ok(PhiValue::new(len, PhiType::Int))
                    }
                    _ => Err(PhiError::new(
                        format!("Cannot get length of non-array variable '{}'", string),
                        PhiErrorType::InvalidOperation,
                    )),
                }
            }
            PhiExpr::Call(string, args) => {
                if compiler
                    .modules
                    .last()
                    .unwrap()
                    .functions
                    .contains_key(string)
                {
                    let func = compiler.get_function(string.to_string())?.clone();
                    self.compile_call(
                        compiler,
                        module,
                        symbols,
                        builder,
                        func.name.clone(),
                        args.clone(),
                    )
                } else {
                    return Err(PhiError::new(
                        format!("Function '{}' not found", string),
                        PhiErrorType::InvalidIdentifier,
                    ));
                }
            }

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
                    (PhiType::Str, PhiType::Str) => {
                        let ssa = call_phi_concat_string(
                            compiler,
                            module,
                            builder,
                            left_value.value,
                            right_value.value,
                        );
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
                left_value.type_decl.is_type(
                    compiler,
                    symbols,
                    builder,
                    right_value.type_decl.clone(),
                )?;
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
                left_value.type_decl.is_type(
                    compiler,
                    symbols,
                    builder,
                    right_value.type_decl.clone(),
                )?;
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
                left_value.type_decl.is_type(
                    compiler,
                    symbols,
                    builder,
                    right_value.type_decl.clone(),
                )?;
                let ssa = builder.ins().band(left_value.value, right_value.value);
                Ok(PhiValue::new(ssa, left_value.type_decl.clone()))
            }
            PhiExpr::Or(left, right) => {
                let left_value =
                    left.compile_expr(compiler, module, symbols, return_type.clone(), builder)?;
                let right_value =
                    right.compile_expr(compiler, module, symbols, return_type.clone(), builder)?;
                left_value.type_decl.is_type(
                    compiler,
                    symbols,
                    builder,
                    right_value.type_decl.clone(),
                )?;
                let ssa = builder.ins().bor(left_value.value, right_value.value);
                Ok(PhiValue::new(ssa, left_value.type_decl.clone()))
            }
            PhiExpr::Xor(left, right) => {
                let left_value =
                    left.compile_expr(compiler, module, symbols, return_type.clone(), builder)?;
                let right_value =
                    right.compile_expr(compiler, module, symbols, return_type.clone(), builder)?;
                left_value.type_decl.is_type(
                    compiler,
                    symbols,
                    builder,
                    right_value.type_decl.clone(),
                )?;
                let ssa = builder.ins().bxor(left_value.value, right_value.value);
                Ok(PhiValue::new(ssa, left_value.type_decl.clone()))
            }
            PhiExpr::Shl(left, right) => {
                let left_value =
                    left.compile_expr(compiler, module, symbols, return_type.clone(), builder)?;
                let right_value =
                    right.compile_expr(compiler, module, symbols, return_type.clone(), builder)?;
                left_value.type_decl.is_type(
                    compiler,
                    symbols,
                    builder,
                    right_value.type_decl.clone(),
                )?;
                let ssa = builder.ins().ishl(left_value.value, right_value.value);
                Ok(PhiValue::new(ssa, left_value.type_decl.clone()))
            }
            PhiExpr::Shr(left, right) => {
                let left_value =
                    left.compile_expr(compiler, module, symbols, return_type.clone(), builder)?;
                let right_value =
                    right.compile_expr(compiler, module, symbols, return_type.clone(), builder)?;
                left_value.type_decl.is_type(
                    compiler,
                    symbols,
                    builder,
                    right_value.type_decl.clone(),
                )?;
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
