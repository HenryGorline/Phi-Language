use crate::compiler::phi_compiler::PhiCompiler;
use crate::compiler::phi_runtime::{
    call_phi_alloc, call_phi_concat_string, call_phi_write_bool, call_phi_write_char,
    call_phi_write_float, call_phi_write_int,
};
use crate::error::phi_error::{PhiError, PhiErrorType};
use crate::expr::phi_arg::PhiArg;
use crate::expr::phi_value::PhiValue;
use crate::func::phi_context::{PhiFuncContext, get_function_reference};
use crate::sym::phi_var::PhiVar;
use crate::types::phi_type::PhiType;
use cranelift::frontend::FunctionBuilder;
use cranelift::prelude::isa::CallConv;
use cranelift::prelude::types::{F32, F64, I8, I16, I32, I64};
use cranelift::prelude::{AbiParam, FloatCC, InstBuilder, IntCC, MemFlags, Signature, StackSlotData, StackSlotKind};
use cranelift_jit::JITModule;
use cranelift_module::{Linkage, Module};
use indexmap::IndexMap;

#[derive(Clone, Debug, PartialEq)]
pub enum PhiExpr {
    Bool(bool),
    Char(char),
    Float32(f32),
    Float64(f64),
    Int8(i8),
    Int16(i16),
    Int32(i32),
    Int64(i64),
    String(String),

    As(PhiType, i64),
    New(PhiType),
    NewWrite(Box<PhiExpr>),
    NewSized(PhiType, Box<PhiExpr>),
    Write(Box<PhiExpr>),
    Qualifier(String),
    RefQualifier(String),
    PtrQualifier(String),
    DeRefQualifier(String),
    OffsetQualifier(String, Box<PhiExpr>),
    Span(Vec<PhiExpr>),
    Call(String, Vec<PhiType>, Vec<PhiArg>),
    Initialize(String, Vec<PhiType>, Vec<PhiExpr>),
    EnumInitialize(String, String, Vec<PhiExpr>),
    Construct(String, Vec<PhiType>, Vec<PhiExpr>),
    CallVirtual(String, String, Vec<PhiArg>),
    PropertyQualifier(String, String),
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
    Neg(Box<PhiExpr>),

    Select(Box<PhiExpr>, Box<PhiExpr>, Box<PhiExpr>),
}
pub fn compile_call(
    compiler: &mut PhiCompiler,
    module: &mut JITModule,
    context: &mut PhiFuncContext,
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
            match arg {
                PhiArg::Expr(expr) => {
                    let default_value = expr.compile_expr(compiler, module, context, builder)?;
                    param.type_.is_type(
                        compiler,
                        &mut context.symbols,
                        builder,
                        default_value.type_decl,
                    )?;
                    arguments.push(default_value.value);
                }
                PhiArg::Var(name) => match param.type_.clone() {
                    PhiType::Ref(ptr_type) => {
                        let slot = builder.create_sized_stack_slot(StackSlotData::new(
                            StackSlotKind::ExplicitSlot,
                            ptr_type.size(compiler)?,
                            1,
                        ));
                        let addr = builder.ins().stack_addr(I64, slot, 0);
                        context
                            .symbols
                            .insert_var(&name, PhiVar::new(*ptr_type, slot, true));
                        arguments.push(addr);
                    }
                    _ => {}
                },
            }
        } else if let Some(default) = &param.default {
            let default_value = default.compile_expr(compiler, module, context, builder)?;
            param.type_.is_type(
                compiler,
                &mut context.symbols,
                builder,
                default_value.type_decl,
            )?;
            arguments.push(default_value.value);
        } else {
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
    let func_ref = get_function_reference(module, context, builder, func.clone());
    let call = builder.ins().call(func_ref, &arguments);
    let ssa = builder.inst_results(call);

    if ssa.len() > 0 {
        Ok(PhiValue::new(ssa[0], func.return_type))
    } else {
        Ok(PhiValue::new(builder.ins().iconst(I64, 0), PhiType::Void))
    }
}
pub fn compile_intrinsic_call(
    compiler: &mut PhiCompiler,
    module: &mut JITModule,
    context: &mut PhiFuncContext,
    builder: &mut FunctionBuilder,
    string: String,
    args: Vec<PhiArg>,
) -> Result<PhiValue, PhiError> {
    let func = compiler.intrinsics.get(&string).unwrap().clone();
    let mut arguments = Vec::new();
    let mut signature = Signature::new(CallConv::WindowsFastcall);
    signature.returns.push(AbiParam::new(func.return_type.clone().to_raw()?));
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
            match arg {
                PhiArg::Expr(expr) => {
                    let default_value = expr.compile_expr(compiler, module, context, builder)?;
                    param.is_type(
                        compiler,
                        &mut context.symbols,
                        builder,
                        default_value.type_decl,
                    )?;
                    arguments.push(default_value.value);
                    signature.params.push(AbiParam::new(param.to_raw()?));
                }
                PhiArg::Var(name) => match param.clone() {
                    PhiType::Ref(ptr_type) => {
                        let slot = builder.create_sized_stack_slot(StackSlotData::new(
                            StackSlotKind::ExplicitSlot,
                            ptr_type.size(compiler)?,
                            1,
                        ));
                        let addr = builder.ins().stack_addr(I64, slot, 0);
                        context
                            .symbols
                            .insert_var(&name, PhiVar::new(*ptr_type, slot, true));
                        arguments.push(addr);
                    }
                    _ => {}
                },
            }
        } else {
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
    let func_id = module.declare_function(&func.name, Linkage::Import, &signature).unwrap();
    let func_ref = module.declare_func_in_func(func_id, builder.func);
    let call = builder.ins().call(func_ref, &arguments);
    let ssa = builder.inst_results(call);

    if ssa.len() > 0 {
        Ok(PhiValue::new(ssa[0], func.return_type))
    } else {
        Ok(PhiValue::new(builder.ins().iconst(I64, 0), PhiType::Void))
    }
}
impl PhiExpr {
    pub fn pass_types(
        &mut self,
        compiler: &PhiCompiler,
        type_map: IndexMap<String, PhiType>,
    ) -> Result<(), PhiError> {
        match self {
            PhiExpr::New(type_decl) => {
                compiler.pass_types(type_decl, type_map)?;
            }
            PhiExpr::NewSized(type_decl, size_expr) => {
                compiler.pass_types(type_decl, type_map.clone())?;
                size_expr.pass_types(compiler, type_map)?;
            }
            PhiExpr::As(type_decl, _) => {
                compiler.pass_types(type_decl, type_map)?;
            }
            PhiExpr::Call(_, types, args) => {
                for type_decl in types {
                    compiler.pass_types(type_decl, type_map.clone())?;
                }
            }
            PhiExpr::Initialize(_, types, args) => {
                for type_decl in types {
                    compiler.pass_types(type_decl, type_map.clone())?;
                }
            }
            PhiExpr::Add(left, right) => {
                left.pass_types(compiler, type_map.clone())?;
                right.pass_types(compiler, type_map.clone())?;
            }
            PhiExpr::Sub(left, right) => {
                left.pass_types(compiler, type_map.clone())?;
                right.pass_types(compiler, type_map.clone())?;
            }
            PhiExpr::Mul(left, right) => {
                left.pass_types(compiler, type_map.clone())?;
                right.pass_types(compiler, type_map.clone())?;
            }
            PhiExpr::Div(left, right) => {
                left.pass_types(compiler, type_map.clone())?;
                right.pass_types(compiler, type_map.clone())?;
            }
            PhiExpr::Mod(left, right) => {
                left.pass_types(compiler, type_map.clone())?;
                right.pass_types(compiler, type_map.clone())?;
            }
            PhiExpr::Eq(left, right) => {
                left.pass_types(compiler, type_map.clone())?;
                right.pass_types(compiler, type_map.clone())?;
            }
            PhiExpr::Neq(left, right) => {
                left.pass_types(compiler, type_map.clone())?;
                right.pass_types(compiler, type_map.clone())?;
            }
            PhiExpr::Gt(left, right) => {
                left.pass_types(compiler, type_map.clone())?;
                right.pass_types(compiler, type_map.clone())?;
            }
            PhiExpr::Gte(left, right) => {
                left.pass_types(compiler, type_map.clone())?;
                right.pass_types(compiler, type_map.clone())?;
            }
            PhiExpr::Lt(left, right) => {
                left.pass_types(compiler, type_map.clone())?;
                right.pass_types(compiler, type_map.clone())?;
            }
            PhiExpr::Lte(left, right) => {
                left.pass_types(compiler, type_map.clone())?;
                right.pass_types(compiler, type_map.clone())?;
            }
            _ => {}
        }
        Ok(())
    }
    pub fn compile_string(
        &self,
        compiler: &mut PhiCompiler,
        module: &mut JITModule,
        context: &mut PhiFuncContext,
        builder: &mut FunctionBuilder,
        string: &String,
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
        context: &mut PhiFuncContext,
        builder: &mut FunctionBuilder,
        expr: Box<PhiExpr>,
    ) -> Result<PhiValue, PhiError> {
        let value = expr.compile_expr(compiler, module, context, builder)?;
        match value.type_decl {
            PhiType::Bool => {
                let ptr = call_phi_write_bool(compiler, module, builder, value.value);
                Ok(PhiValue::new(ptr, PhiType::Str))
            }
            PhiType::Char => {
                let ptr = call_phi_write_char(compiler, module, builder, value.value);
                Ok(PhiValue::new(ptr, PhiType::Str))
            }
            PhiType::Float32 | PhiType::Float64 => {
                let ptr = call_phi_write_float(compiler, module, builder, value.value);
                Ok(PhiValue::new(ptr, PhiType::Str))
            }
            PhiType::Int8 | PhiType::Int16 | PhiType::Int32 | PhiType::Int64 => {
                let ptr = call_phi_write_int(compiler, module, builder, value.value);
                Ok(PhiValue::new(ptr, PhiType::Str))
            }

            _ => Err(PhiError::new(
                format!("Cannot write type {}", value.type_decl.to_string()),
                PhiErrorType::InvalidArgument,
            )),
        }
    }

    pub fn compile_expr(
        &self,
        compiler: &mut PhiCompiler,
        module: &mut JITModule,
        context: &mut PhiFuncContext,
        builder: &mut FunctionBuilder,
    ) -> Result<PhiValue, PhiError> {
        match self {
            PhiExpr::Bool(b) => {
                let ssa = builder.ins().iconst(I8, *b as i64);
                Ok(PhiValue::new(ssa, PhiType::Bool))
            }
            PhiExpr::Char(c) => {
                let ssa = builder.ins().iconst(I8, *c as i64);
                Ok(PhiValue::new(ssa, PhiType::Char))
            }
            PhiExpr::Float32(f) => {
                let ssa = builder.ins().f32const(*f);
                Ok(PhiValue::new(ssa, PhiType::Float32))
            }
            PhiExpr::Float64(f) => {
                let ssa = builder.ins().f64const(*f);
                Ok(PhiValue::new(ssa, PhiType::Float64))
            }
            PhiExpr::Int8(i) => {
                let ssa = builder.ins().iconst(I8, *i as i64);
                Ok(PhiValue::new(ssa, PhiType::Int8))
            }
            PhiExpr::Int16(i) => {
                let ssa = builder.ins().iconst(I16, *i as i64);
                Ok(PhiValue::new(ssa, PhiType::Int16))
            }
            PhiExpr::Int32(i) => {
                let ssa = builder.ins().iconst(I32, *i as i64);
                Ok(PhiValue::new(ssa, PhiType::Int32))
            }
            PhiExpr::Int64(i) => {
                let ssa = builder.ins().iconst(I64, *i as i64);
                Ok(PhiValue::new(ssa, PhiType::Int64))
            }
            PhiExpr::String(string) => {
                self.compile_string(compiler, module, context, builder, string)
            }
            PhiExpr::As(type_, value) => match type_ {
                PhiType::Float32 => {
                    let ssa = builder.ins().iconst(I64, *value);
                    let float = builder.ins().fcvt_from_sint(F32, ssa);
                    Ok(PhiValue::new(float, PhiType::Float32))
                }
                PhiType::Float64 => {
                    let ssa = builder.ins().iconst(I64, *value);
                    let float = builder.ins().fcvt_from_sint(F64, ssa);
                    Ok(PhiValue::new(float, PhiType::Float64))
                }
                _ => {
                    let ssa = builder.ins().iconst(type_.to_raw()?, *value);
                    Ok(PhiValue::new(ssa, type_.clone()))
                }
            },
            PhiExpr::New(type_) => {
                let size = builder.ins().iconst(I64, type_.size(compiler)? as i64);
                let ptr = call_phi_alloc(compiler, module, builder, size);
                Ok(PhiValue::new(ptr, PhiType::Ptr(Box::new(type_.clone()))))
            }
            PhiExpr::NewWrite(type_) => {
                let value = type_.compile_expr(compiler, module, context, builder)?;
                let size = builder
                    .ins()
                    .iconst(I64, value.type_decl.size(compiler)? as i64);
                let ptr = call_phi_alloc(compiler, module, builder, size);
                builder.ins().store(MemFlags::new(), value.value, ptr, 0);
                Ok(PhiValue::new(
                    ptr,
                    PhiType::Ptr(Box::new(value.type_decl.clone())),
                ))
            }
            PhiExpr::NewSized(type_, size_expr) => {
                let size_value = size_expr.compile_expr(compiler, module, context, builder)?;
                let element_size = type_.size(compiler)? as i64;
                let total_size = builder.ins().imul_imm(size_value.value, element_size);
                let ptr = call_phi_alloc(compiler, module, builder, total_size);
                Ok(PhiValue::new(
                    ptr,
                    PhiType::Span(Box::new(type_.clone())),
                ))
            }
            PhiExpr::Write(expr) => {
                self.compile_write(compiler, module, context, builder, expr.clone())
            }
            PhiExpr::Qualifier(string) => {
                let var = context.symbols.get_var(string)?.clone();
                match var.type_decl {
                    PhiType::Ref(type_) => {
                        let ssa = builder.ins().stack_load(type_.to_raw()?, var.slot, 0);
                        let loaded = builder.ins().load(type_.to_raw()?, MemFlags::new(), ssa, 0);
                        Ok(PhiValue::new(loaded, *type_))
                    }
                    _ => {
                        let ssa = builder
                            .ins()
                            .stack_load(var.type_decl.to_raw()?, var.slot, 0);
                        Ok(PhiValue::new(ssa, var.type_decl))
                    }
                }
            }
            PhiExpr::RefQualifier(string) => {
                let var = context.symbols.get_var(string)?;
                let ssa = builder.ins().stack_addr(I64, var.slot, 0);
                Ok(PhiValue::new(
                    ssa,
                    PhiType::Ref(Box::new(var.type_decl.clone())),
                ))
            }
            PhiExpr::PtrQualifier(string) => {
                let var = context.symbols.get_var(string)?;
                let ssa = builder.ins().stack_addr(I64, var.slot, 0);
                Ok(PhiValue::new(
                    ssa,
                    PhiType::Ptr(Box::new(var.type_decl.clone())),
                ))
            }
            PhiExpr::DeRefQualifier(string) => {
                let var = context.symbols.get_var(string)?;
                match var.type_decl.clone() {
                    PhiType::Ptr(ref_type) => {
                        let ssa = builder.ins().stack_load(I64, var.slot, 0);
                        let load = builder
                            .ins()
                            .load(ref_type.to_raw()?, MemFlags::new(), ssa, 0);
                        Ok(PhiValue::new(load, *ref_type))
                    }
                    _ => Err(PhiError::new(
                        format!("Cannot dereference non-pointer variable '{}'", string),
                        PhiErrorType::InvalidOperation,
                    )),
                }
            }
            PhiExpr::OffsetQualifier(name, offset) => {
                let offset_value = offset.compile_expr(compiler, module, context, builder)?;
                let var = context.symbols.get_var(name)?;
                match var.type_decl.clone() {
                    PhiType::Span(ref_type) => {
                        let ssa = builder.ins().stack_load(I64, var.slot, 0);
                        let element_size =
                            builder.ins().iconst(I64, ref_type.size(compiler)? as i64);
                        let byte_offset = builder.ins().imul(offset_value.value, element_size);
                        let offset_ptr = builder.ins().iadd(ssa, byte_offset);
                        let load =
                            builder
                                .ins()
                                .load(ref_type.to_raw()?, MemFlags::new(), offset_ptr, 0);
                        Ok(PhiValue::new(load, *ref_type))
                    }
                    _ => Err(PhiError::new(
                        format!("Cannot apply offset to non-span variable '{}'", name),
                        PhiErrorType::InvalidOperation,
                    )),
                }
            }
            PhiExpr::Span(exprs) => {
                let mut values = vec![];
                for expr in exprs {
                    let value = expr.compile_expr(compiler, module, context, builder)?;
                    values.push(value);
                }
                if values.get(0).is_none() {
                    return Err(PhiError::new(
                        "Cannot create empty span".to_string(),
                        PhiErrorType::InvalidArgument,
                    ));
                }
                let type_ = values[0].type_decl.clone();
                for value in &values {
                    if value.type_decl != type_ {
                        return Err(PhiError::new(
                            "All elements of a span must have the same type".to_string(),
                            PhiErrorType::InvalidArgument,
                        ));
                    }
                }
                let size = builder
                    .ins()
                    .iconst(I64, values.len() as i64 * type_.size(compiler)? as i64);
                let ptr = call_phi_alloc(compiler, module, builder, size);
                let mut offset = builder.ins().iconst(I64, 0);
                for value in &values {
                    let offset_ptr = builder.ins().iadd(ptr, offset);
                    let size = builder
                        .ins()
                        .iconst(I64, value.type_decl.size(compiler)? as i64);
                    builder
                        .ins()
                        .store(MemFlags::new(), value.value, offset_ptr, 0);
                    offset = builder.ins().iadd(offset, size);
                }
                Ok(PhiValue::new(ptr, PhiType::Span(Box::new(type_))))
            }
            PhiExpr::Call(string, types, args) => {
                if compiler.intrinsics.contains_key(string) {
                    compile_intrinsic_call(compiler, module, context, builder, string.clone(), args.clone())
                } else {
                    let string = if types.len() > 0 {
                        format!(
                            "{}<{}>",
                            string,
                            types
                                .iter()
                                .map(|t| t.to_string())
                                .collect::<Vec<_>>()
                                .join("_")
                        )
                    } else {
                        string.to_string()
                    };
                    if compiler
                        .modules
                        .last()
                        .unwrap()
                        .functions
                        .contains_key(&string)
                    {
                        let func = compiler.get_function(string.to_string())?;
                        compile_call(compiler, module, context, builder, func.name, args.clone())
                    } else {
                        return Err(PhiError::new(
                            format!("Function '{}' not found", string),
                            PhiErrorType::InvalidIdentifier,
                        ));
                    }
                }
            }
            PhiExpr::Initialize(name, types, args) => {
                let class_name = if types.len() > 0 {
                    format!(
                        "{}<{}>",
                        name,
                        types
                            .iter()
                            .map(|t| t.to_string())
                            .collect::<Vec<_>>()
                            .join(",")
                    )
                } else {
                    name.to_string()
                };
                let class = compiler.get_class(class_name)?;
                let size = class.size(compiler)?;
                let size_value = builder.ins().iconst(I64, size as i64);
                let ptr = call_phi_alloc(compiler, module, builder, size_value);
                let mut offset = builder.ins().iconst(I64, 0);
                for arg in args {
                    let value = arg.compile_expr(compiler, module, context, builder)?;
                    let offset_ptr = builder.ins().iadd(ptr, offset);
                    builder
                        .ins()
                        .store(MemFlags::new(), value.value, offset_ptr, 0);
                    offset = builder
                        .ins()
                        .iadd_imm(offset, value.type_decl.size(compiler)? as i64);
                }
                Ok(PhiValue::new(ptr, PhiType::Class(name.to_string(), types.to_vec())))
            }
            PhiExpr::EnumInitialize(enum_name, variant_name, args) => {
                let enum_ = compiler.get_enum(enum_name.to_string())?;
                let variant = enum_.variant(variant_name)?;
                let tag = builder.ins().iconst(I8, variant.1 as i64);
                let size = builder.ins().iconst(I64, enum_.size(compiler)? as i64 + 1);
                let ptr = call_phi_alloc(compiler, module, builder, size);
                builder.ins().store(MemFlags::new(), tag, ptr, 0);
                let mut current_offset = 1; // Start after the tag byte
                for (i, arg) in args.iter().enumerate() {
                    let value = arg.compile_expr(compiler, module, context, builder)?;
                    let offset_value = builder.ins().iconst(I64, current_offset);
                    let offset_ptr = builder.ins().iadd(ptr, offset_value);
                    builder
                        .ins()
                        .store(MemFlags::new(), value.value, offset_ptr, 0);
                    current_offset += value.type_decl.size(compiler)? as i64;
                }
                Ok(PhiValue::new(ptr, PhiType::Enum(enum_name.to_string())))
            }
            PhiExpr::Construct(name, types, args) => {
                let mut arguments = vec![];
                for arg in args {
                    arguments.push(
                        arg.compile_expr(compiler, module, context, builder)?
                            .type_decl
                            .to_string(),
                    );
                }
                let class_name = if types.len() > 0 {
                    format!(
                        "{}<{}>",
                        name,
                        types
                            .iter()
                            .map(|t| t.to_string())
                            .collect::<Vec<_>>()
                            .join(",")
                    )
                } else {
                    name.to_string()
                };
                let name = format!("{}.New_{}", class_name, arguments.join("_"));
                let value = compile_call(
                    compiler,
                    module,
                    context,
                    builder,
                    name,
                    args.iter().map(|arg| PhiArg::Expr(arg.clone())).collect(),
                )?;
                Ok(value)
            }
            PhiExpr::CallVirtual(name, method, args) => {
                let object_value = context.symbols.get_var(name)?;
                match object_value.type_decl.clone() {
                    PhiType::Class(class_name, vec) => {
                        let class_name = if vec.is_empty() {
                            class_name.clone()
                        } else {
                            format!(
                                "{}<{}>",
                                class_name,
                                vec.iter()
                                    .map(|t| t.to_string())
                                    .collect::<Vec<_>>()
                                    .join("_")
                            )
                        };
                        
                        let method_name = format!("{}.{}", class_name, method);
                        let method = compiler.get_function(method_name.clone())?;
                        let mut new_args = vec![PhiArg::Expr(PhiExpr::Qualifier(name.clone()))];

                        new_args.extend(args.clone());
                        compile_call(
                            compiler,
                            module,
                            context,
                            builder,
                            method.name.clone(),
                            new_args.clone(),
                        )
                    }
                    _ => Err(PhiError::new(
                        format!(
                            "Cannot call method on non-class variable '{}'",
                            object_value.type_decl.to_string()
                        ),
                        PhiErrorType::InvalidOperation,
                    )),
                }
            }
            PhiExpr::PropertyQualifier(object, property) => {
                let object_value = context.symbols.get_var(object)?;
                match object_value.type_decl.clone() {
                    PhiType::Class(class_name, vec) => {
                        let class_name = if vec.is_empty() {
                            class_name.clone()
                        } else {
                            format!(
                                "{}<{}>",
                                class_name,
                                vec.iter()
                                    .map(|t| t.to_string())
                                    .collect::<Vec<_>>()
                                    .join(",")
                            )
                        };
                        let class = compiler.get_class(class_name)?;
                        let field = class.offset(compiler, property)?;
                        let ptr = builder.ins().stack_load(I64, object_value.slot, 0);
                        let addr = builder.ins().iadd_imm(ptr, field.1 as i64);
                        let load =
                            builder
                                .ins()
                                .load(field.0.type_.to_raw()?, MemFlags::new(), addr, 0);
                        Ok(PhiValue::new(load, field.0.type_))
                    }
                    _ => Err(PhiError::new(
                        format!(
                            "Cannot access property of non-class variable '{}'",
                            object_value.type_decl.to_string()
                        ),
                        PhiErrorType::InvalidOperation,
                    )),
                }
            }

            PhiExpr::Add(left, right) => {
                let left_value = left.compile_expr(compiler, module, context, builder)?;
                let right_value = right.compile_expr(compiler, module, context, builder)?;
                match (left_value.type_decl.clone(), right_value.type_decl.clone()) {
                    (
                        PhiType::Int8 | PhiType::Int16 | PhiType::Int32 | PhiType::Int64,
                        PhiType::Int8 | PhiType::Int16 | PhiType::Int32 | PhiType::Int64,
                    ) => {
                        let ssa = builder.ins().iadd(left_value.value, right_value.value);
                        Ok(PhiValue::new(ssa, left_value.type_decl))
                    }
                    (PhiType::Float32 | PhiType::Float64, PhiType::Float32 | PhiType::Float64) => {
                        let ssa = builder.ins().fadd(left_value.value, right_value.value);
                        Ok(PhiValue::new(ssa, left_value.type_decl))
                    }
                    (
                        PhiType::Ptr(_),
                        PhiType::Int8 | PhiType::Int16 | PhiType::Int32 | PhiType::Int64,
                    ) => {
                        let ssa = builder.ins().iadd(left_value.value, right_value.value);
                        Ok(PhiValue::new(ssa, left_value.type_decl))
                    }
                    (PhiType::Str, PhiType::Str) => {
                        let ssa = call_phi_concat_string(
                            compiler,
                            module,
                            builder,
                            left_value.value,
                            right_value.value,
                        );
                        Ok(PhiValue::new(ssa, left_value.type_decl))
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
                let left_value = left.compile_expr(compiler, module, context, builder)?;
                let right_value = right.compile_expr(compiler, module, context, builder)?;
                match (left_value.type_decl.clone(), right_value.type_decl.clone()) {
                    (
                        PhiType::Int8 | PhiType::Int16 | PhiType::Int32 | PhiType::Int64,
                        PhiType::Int8 | PhiType::Int16 | PhiType::Int32 | PhiType::Int64,
                    ) => {
                        let ssa = builder.ins().isub(left_value.value, right_value.value);
                        Ok(PhiValue::new(ssa, left_value.type_decl))
                    }
                    (PhiType::Float32 | PhiType::Float64, PhiType::Float32 | PhiType::Float64) => {
                        let ssa = builder.ins().fsub(left_value.value, right_value.value);
                        Ok(PhiValue::new(ssa, left_value.type_decl))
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
                let left_value = left.compile_expr(compiler, module, context, builder)?;
                let right_value = right.compile_expr(compiler, module, context, builder)?;
                match (left_value.type_decl.clone(), right_value.type_decl.clone()) {
                    (
                        PhiType::Int8 | PhiType::Int16 | PhiType::Int32 | PhiType::Int64,
                        PhiType::Int8 | PhiType::Int16 | PhiType::Int32 | PhiType::Int64,
                    ) => {
                        let ssa = builder.ins().imul(left_value.value, right_value.value);
                        Ok(PhiValue::new(ssa, left_value.type_decl))
                    }
                    (PhiType::Float32 | PhiType::Float64, PhiType::Float32 | PhiType::Float64) => {
                        let ssa = builder.ins().fmul(left_value.value, right_value.value);
                        Ok(PhiValue::new(ssa, left_value.type_decl))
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
                let left_value = left.compile_expr(compiler, module, context, builder)?;
                let right_value = right.compile_expr(compiler, module, context, builder)?;
                match (left_value.type_decl.clone(), right_value.type_decl.clone()) {
                    (
                        PhiType::Int8 | PhiType::Int16 | PhiType::Int32 | PhiType::Int64,
                        PhiType::Int8 | PhiType::Int16 | PhiType::Int32 | PhiType::Int64,
                    ) => {
                        let ssa = builder.ins().sdiv(left_value.value, right_value.value);
                        Ok(PhiValue::new(ssa, left_value.type_decl))
                    }
                    (PhiType::Float32 | PhiType::Float64, PhiType::Float32 | PhiType::Float64) => {
                        let ssa = builder.ins().fdiv(left_value.value, right_value.value);
                        Ok(PhiValue::new(ssa, left_value.type_decl))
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
                let left_value = left.compile_expr(compiler, module, context, builder)?;
                let right_value = right.compile_expr(compiler, module, context, builder)?;
                match (left_value.type_decl.clone(), right_value.type_decl.clone()) {
                    (
                        PhiType::Int8 | PhiType::Int16 | PhiType::Int32 | PhiType::Int64,
                        PhiType::Int8 | PhiType::Int16 | PhiType::Int32 | PhiType::Int64,
                    ) => {
                        let ssa = builder.ins().srem(left_value.value, right_value.value);
                        Ok(PhiValue::new(ssa, left_value.type_decl))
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
                let left_value = left.compile_expr(compiler, module, context, builder)?;
                let right_value = right.compile_expr(compiler, module, context, builder)?;
                match (left_value.type_decl.clone(), right_value.type_decl.clone()) {
                    (
                        PhiType::Int8 | PhiType::Int16 | PhiType::Int32 | PhiType::Int64,
                        PhiType::Int8 | PhiType::Int16 | PhiType::Int32 | PhiType::Int64,
                    ) => {
                        let ssa = builder.ins().smin(left_value.value, right_value.value);
                        Ok(PhiValue::new(ssa, left_value.type_decl))
                    }
                    (PhiType::Float32 | PhiType::Float64, PhiType::Float32 | PhiType::Float64) => {
                        let ssa = builder.ins().fmin(left_value.value, right_value.value);
                        Ok(PhiValue::new(ssa, left_value.type_decl))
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
                let left_value = left.compile_expr(compiler, module, context, builder)?;
                let right_value = right.compile_expr(compiler, module, context, builder)?;
                match (left_value.type_decl.clone(), right_value.type_decl.clone()) {
                    (
                        PhiType::Int8 | PhiType::Int16 | PhiType::Int32 | PhiType::Int64,
                        PhiType::Int8 | PhiType::Int16 | PhiType::Int32 | PhiType::Int64,
                    ) => {
                        let ssa = builder.ins().smax(left_value.value, right_value.value);
                        Ok(PhiValue::new(ssa, left_value.type_decl))
                    }
                    (PhiType::Float32 | PhiType::Float64, PhiType::Float32 | PhiType::Float64) => {
                        let ssa = builder.ins().fmax(left_value.value, right_value.value);
                        Ok(PhiValue::new(ssa, left_value.type_decl))
                    }
                    _ => Err(PhiError::new(
                        format!(
                            "Invalid types for maximum: '{}', '{}'",
                            left_value.type_decl.to_string(),
                            right_value.type_decl.to_string()
                        ),
                        PhiErrorType::InvalidOperation,
                    )),
                }
            }
            PhiExpr::Gt(left, right) => {
                let left_value = left.compile_expr(compiler, module, context, builder)?;
                let right_value = right.compile_expr(compiler, module, context, builder)?;
                match (left_value.type_decl.clone(), right_value.type_decl.clone()) {
                    (
                        PhiType::Int8 | PhiType::Int16 | PhiType::Int32 | PhiType::Int64,
                        PhiType::Int8 | PhiType::Int16 | PhiType::Int32 | PhiType::Int64,
                    ) => {
                        let ssa = builder.ins().icmp(
                            IntCC::SignedGreaterThan,
                            left_value.value,
                            right_value.value,
                        );
                        Ok(PhiValue::new(ssa, PhiType::Bool))
                    }
                    (PhiType::Float32 | PhiType::Float64, PhiType::Float32 | PhiType::Float64) => {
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
                let left_value = left.compile_expr(compiler, module, context, builder)?;
                let right_value = right.compile_expr(compiler, module, context, builder)?;
                match (left_value.type_decl.clone(), right_value.type_decl.clone()) {
                    (
                        PhiType::Int8 | PhiType::Int16 | PhiType::Int32 | PhiType::Int64,
                        PhiType::Int8 | PhiType::Int16 | PhiType::Int32 | PhiType::Int64,
                    ) => {
                        let ssa = builder.ins().icmp(
                            IntCC::SignedLessThan,
                            left_value.value,
                            right_value.value,
                        );
                        Ok(PhiValue::new(ssa, PhiType::Bool))
                    }
                    (PhiType::Float32 | PhiType::Float64, PhiType::Float32 | PhiType::Float64) => {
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
                let left_value = left.compile_expr(compiler, module, context, builder)?;
                let right_value = right.compile_expr(compiler, module, context, builder)?;
                match (left_value.type_decl.clone(), right_value.type_decl.clone()) {
                    (
                        PhiType::Int8 | PhiType::Int16 | PhiType::Int32 | PhiType::Int64,
                        PhiType::Int8 | PhiType::Int16 | PhiType::Int32 | PhiType::Int64,
                    ) => {
                        let ssa = builder.ins().icmp(
                            IntCC::SignedGreaterThanOrEqual,
                            left_value.value,
                            right_value.value,
                        );
                        Ok(PhiValue::new(ssa, PhiType::Bool))
                    }
                    (PhiType::Float32 | PhiType::Float64, PhiType::Float32 | PhiType::Float64) => {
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
                let left_value = left.compile_expr(compiler, module, context, builder)?;
                let right_value = right.compile_expr(compiler, module, context, builder)?;
                match (left_value.type_decl.clone(), right_value.type_decl.clone()) {
                    (
                        PhiType::Int8 | PhiType::Int16 | PhiType::Int32 | PhiType::Int64,
                        PhiType::Int8 | PhiType::Int16 | PhiType::Int32 | PhiType::Int64,
                    ) => {
                        let ssa = builder.ins().icmp(
                            IntCC::SignedLessThanOrEqual,
                            left_value.value,
                            right_value.value,
                        );
                        Ok(PhiValue::new(ssa, PhiType::Bool))
                    }
                    (PhiType::Float32 | PhiType::Float64, PhiType::Float32 | PhiType::Float64) => {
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
                let left_value = left.compile_expr(compiler, module, context, builder)?;
                let right_value = right.compile_expr(compiler, module, context, builder)?;
                left_value.type_decl.is_type(
                    compiler,
                    &mut context.symbols,
                    builder,
                    right_value.type_decl.clone(),
                )?;
                let ssa = match left_value.type_decl {
                    PhiType::Float32 | PhiType::Float64 => {
                        builder
                            .ins()
                            .fcmp(FloatCC::Equal, left_value.value, right_value.value)
                    }
                    _ => builder
                        .ins()
                        .icmp(IntCC::Equal, left_value.value, right_value.value),
                };
                Ok(PhiValue::new(ssa, PhiType::Bool))
            }
            PhiExpr::Neq(left, right) => {
                let left_value = left.compile_expr(compiler, module, context, builder)?;
                let right_value = right.compile_expr(compiler, module, context, builder)?;
                left_value.type_decl.is_type(
                    compiler,
                    &mut context.symbols,
                    builder,
                    right_value.type_decl.clone(),
                )?;
                let ssa = match left_value.type_decl {
                    PhiType::Float32 | PhiType::Float64 => {
                        builder
                            .ins()
                            .fcmp(FloatCC::NotEqual, left_value.value, right_value.value)
                    }
                    _ => builder
                        .ins()
                        .icmp(IntCC::NotEqual, left_value.value, right_value.value),
                };
                Ok(PhiValue::new(ssa, PhiType::Bool))
            }
            PhiExpr::And(left, right) => {
                let left_value = left.compile_expr(compiler, module, context, builder)?;
                let right_value = right.compile_expr(compiler, module, context, builder)?;
                left_value.type_decl.is_type(
                    compiler,
                    &mut context.symbols,
                    builder,
                    right_value.type_decl.clone(),
                )?;
                let ssa = builder.ins().band(left_value.value, right_value.value);
                Ok(PhiValue::new(ssa, left_value.type_decl.clone()))
            }
            PhiExpr::Or(left, right) => {
                let left_value = left.compile_expr(compiler, module, context, builder)?;
                let right_value = right.compile_expr(compiler, module, context, builder)?;
                left_value.type_decl.is_type(
                    compiler,
                    &mut context.symbols,
                    builder,
                    right_value.type_decl.clone(),
                )?;
                let ssa = builder.ins().bor(left_value.value, right_value.value);
                Ok(PhiValue::new(ssa, left_value.type_decl.clone()))
            }
            PhiExpr::Xor(left, right) => {
                let left_value = left.compile_expr(compiler, module, context, builder)?;
                let right_value = right.compile_expr(compiler, module, context, builder)?;
                left_value.type_decl.is_type(
                    compiler,
                    &mut context.symbols,
                    builder,
                    right_value.type_decl.clone(),
                )?;
                let ssa = builder.ins().bxor(left_value.value, right_value.value);
                Ok(PhiValue::new(ssa, left_value.type_decl.clone()))
            }
            PhiExpr::Shl(left, right) => {
                let left_value = left.compile_expr(compiler, module, context, builder)?;
                let right_value = right.compile_expr(compiler, module, context, builder)?;
                left_value.type_decl.is_type(
                    compiler,
                    &mut context.symbols,
                    builder,
                    right_value.type_decl.clone(),
                )?;
                let ssa = builder.ins().ishl(left_value.value, right_value.value);
                Ok(PhiValue::new(ssa, left_value.type_decl.clone()))
            }
            PhiExpr::Shr(left, right) => {
                let left_value = left.compile_expr(compiler, module, context, builder)?;
                let right_value = right.compile_expr(compiler, module, context, builder)?;
                left_value.type_decl.is_type(
                    compiler,
                    &mut context.symbols,
                    builder,
                    right_value.type_decl.clone(),
                )?;
                let ssa = builder.ins().sshr(left_value.value, right_value.value);
                Ok(PhiValue::new(ssa, left_value.type_decl.clone()))
            }
            PhiExpr::Not(expr) => {
                let value = expr.compile_expr(compiler, module, context, builder)?;
                let ssa = builder.ins().bnot(value.value);
                Ok(PhiValue::new(ssa, value.type_decl.clone()))
            }
            PhiExpr::Neg(expr) => {
                let value = expr.compile_expr(compiler, module, context, builder)?;
                match value.type_decl {
                    PhiType::Int8 | PhiType::Int16 | PhiType::Int32 | PhiType::Int64 => {
                        let ssa = builder.ins().ineg(value.value);
                        Ok(PhiValue::new(ssa, value.type_decl.clone()))
                    }
                    PhiType::Float32 | PhiType::Float64 => {
                        let ssa = builder.ins().fneg(value.value);
                        Ok(PhiValue::new(ssa, value.type_decl.clone()))
                    }
                    _ => Err(PhiError::new(
                        "Invalid type for not".to_string(),
                        PhiErrorType::InvalidOperation,
                    )),
                }
            }
            PhiExpr::Select(cond, left, right) => {
                let value = cond.compile_expr(compiler, module, context, builder)?;
                let left_value = left.compile_expr(compiler, module, context, builder)?;
                let right_value = right.compile_expr(compiler, module, context, builder)?;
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
