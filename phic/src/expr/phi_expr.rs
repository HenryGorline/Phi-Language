use crate::compiler::compiler::PhiCompiler;
use crate::error::phi_error::{PhiError, PhiErrorType};
use crate::expr::phi_value::PhiValue;
use crate::func::phi_func::PhiFunc;
use crate::compiler::intrinsic::Intrinsic;
use crate::compiler::runtime::{
    call_phi_alloc, call_phi_bounds, call_phi_concat_string, call_phi_len_string,
    call_phi_reference, call_phi_throw_enum_error, call_phi_write_bool, call_phi_write_char,
    call_phi_write_float, call_phi_write_int,
};
use crate::sym::phi_symbol_table::PhiSymbolTable;
use crate::types::phi_type::PhiType;
use crate::types::pointer_data::{AddressType, PointerData};
use cranelift::frontend::FunctionBuilder;
use cranelift::prelude::types::{I8, I16, I32, I64};
use cranelift::prelude::{
    AbiParam, FloatCC, InstBuilder, IntCC, MemFlags, Signature, StackSlotData, StackSlotKind,
};
use cranelift_module::{Linkage, Module};
use cranelift_object::ObjectModule;
use crate::object::phi_object::generic_name_mangle;
use crate::object::phi_sized::PhiSized;

#[derive(Clone, Debug, PartialEq)]
pub enum PhiExpr {
    NullRef,
    Bool(bool),
    Char(char),
    Float32(f32),
    Float64(f64),
    Int8(i8),
    Int16(i16),
    Int32(i32),
    Int64(i64),
    Uint8(u8),
    Uint16(u16),
    Uint32(u32),
    Uint64(u64),
    String(String),

    Any(Box<PhiExpr>),
    Write(Box<PhiExpr>),
    Alloc(PhiType),
    Qualifier(String),
    RefQualifier(String),
    DeRefQualifier(String),

    Array(PhiType, Vec<PhiExpr>),
    ArrayEmpty(PhiType, Box<PhiExpr>),
    IndexQualifier(String, Box<PhiExpr>),
    LenQualifier(String),
    Call(String, Vec<PhiExpr>),
    CallVirtual(String, String, Vec<PhiExpr>),
    Instance(String, Vec<PhiType>,Vec<PhiExpr>),
    PropertyQualifier(String, String),

    Add(Box<PhiExpr>, Box<PhiExpr>),
    Sub(Box<PhiExpr>, Box<PhiExpr>),
    Mul(Box<PhiExpr>, Box<PhiExpr>),
    Div(Box<PhiExpr>, Box<PhiExpr>),
    Mod(Box<PhiExpr>, Box<PhiExpr>),

    Gt(Box<PhiExpr>, Box<PhiExpr>),
    Lt(Box<PhiExpr>, Box<PhiExpr>),
    Gte(Box<PhiExpr>, Box<PhiExpr>),
    Lte(Box<PhiExpr>, Box<PhiExpr>),
    Eq(Box<PhiExpr>, Box<PhiExpr>),
    Neq(Box<PhiExpr>, Box<PhiExpr>),

    And(Box<PhiExpr>, Box<PhiExpr>),
    Or(Box<PhiExpr>, Box<PhiExpr>),
    Xor(Box<PhiExpr>, Box<PhiExpr>),
    Not(Box<PhiExpr>),
}

impl PhiExpr {
    pub fn compile_string(
        &self,
        compiler: &mut PhiCompiler,
        module: &mut ObjectModule,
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
        module: &mut ObjectModule,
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
            PhiType::Char => {
                let ptr = call_phi_write_char(compiler, module, builder, value.value);
                Ok(PhiValue::new(ptr, PhiType::Str))
            }
            PhiType::Float32 | PhiType::Float64 => {
                let ptr = call_phi_write_float(compiler, module, builder, value.value);
                Ok(PhiValue::new(ptr, PhiType::Str))
            }
            PhiType::Int8
            | PhiType::Int16
            | PhiType::Int32
            | PhiType::Int64
            | PhiType::Uint8
            | PhiType::Uint16
            | PhiType::Uint32
            | PhiType::Uint64 => {
                let ptr = call_phi_write_int(compiler, module, builder, value.value);
                Ok(PhiValue::new(ptr, PhiType::Str))
            }
            _ => Err(PhiError::new(
                format!("Cannot write type {}", value.type_decl.to_string()),
                PhiErrorType::InvalidArgument,
            )),
        }
    }
    pub fn compile_intrinsic_call(
        &self,
        compiler: &mut PhiCompiler,
        module: &mut ObjectModule,
        symbols: &mut PhiSymbolTable,
        return_type: PhiType,
        builder: &mut FunctionBuilder,
        intrinsic: Intrinsic,
        string: String,
        args: Vec<PhiExpr>,
    ) -> Result<PhiValue, PhiError> {
        let mut arguments = Vec::new();
        if intrinsic.parameters.len() < args.len() {
            return Err(PhiError::new(
                format!(
                    "Intrinsic function '{}' takes {} arguments, but {} arguments were provided",
                    string,
                    intrinsic.parameters.len(),
                    args.len()
                ),
                PhiErrorType::InvalidArgument,
            ));
        }
        for (i, param) in intrinsic.parameters.iter().enumerate() {
            if let Some(arg) = args.get(i) {
                let arg_value =
                    arg.compile_expr(compiler, module, symbols, return_type.clone(), builder)?;
                param.is(compiler, symbols, builder, arg_value.type_decl.clone())?;
                arguments.push(arg_value.value);
            } else {
                return Err(PhiError::new(
                    format!(
                        "Intrinsic function '{}' takes {} arguments, but {} arguments were provided",
                        string,
                        intrinsic.parameters.len(),
                        args.len()
                    ),
                    PhiErrorType::InvalidArgument,
                ));
            }
        }
        let mut signature = Signature::new(module.isa().default_call_conv());
        for param in intrinsic.parameters.iter() {
            signature.params.push(AbiParam::new(param.to_raw()?));
        }
        for return_type in intrinsic.return_types.iter() {
            signature.returns.push(AbiParam::new(return_type.to_raw()?));
        }
        let func = module.declare_function(&string, Linkage::Import, &signature);
        let func_ref = module.declare_func_in_func(func.unwrap(), builder.func);
        let call = builder.ins().call(func_ref, &arguments);
        let ssa = builder.inst_results(call);
        if ssa.len() > 0 {
            return Ok(PhiValue::new(ssa[0], intrinsic.return_types[0].clone()));
        } else {
            return Ok(PhiValue::new(
                builder.ins().iconst(I64, 0),
                PhiType::NullRef,
            ));
        }
    }

    pub fn compile_call(
        &self,
        compiler: &mut PhiCompiler,
        module: &mut ObjectModule,
        symbols: &mut PhiSymbolTable,
        return_type: PhiType,
        builder: &mut FunctionBuilder,
        func: PhiFunc,
        string: String,
        args: Vec<PhiExpr>,
    ) -> Result<PhiValue, PhiError> {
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
                let arg_value =
                    arg.compile_expr(compiler, module, symbols, return_type.clone(), builder)?;
                if param.type_.is_heap() {
                    call_phi_reference(compiler, module, builder, arg_value.value);
                }
                param
                    .type_
                    .is(compiler, symbols, builder, arg_value.type_decl.clone())?;
                arguments.push(
                    arg_value.value
                );
            } else if let Some(default) = &param.default {
                let default_value = default.compile_expr(
                    compiler,
                    module,
                    symbols,
                    param.type_.clone(),
                    builder,
                )?;
                if param.type_.is_heap() {
                    call_phi_reference(compiler, module, builder, default_value.value);
                }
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
        let id = func.id.unwrap();
        let func_ref = module.declare_func_in_func(id, builder.func);
        let call = builder.ins().call(func_ref, &arguments);
        let ssa = builder.inst_results(call);
        if ssa.len() > 0 {
            return Ok(PhiValue::new(ssa[0], func.return_type.clone()));
        } else {
            return Ok(PhiValue::new(
                builder.ins().iconst(I64, 0),
                PhiType::NullRef,
            ));
        }
    }
    pub fn compile_expr(
        &self,
        compiler: &mut PhiCompiler,
        module: &mut ObjectModule,
        symbols: &mut PhiSymbolTable,
        return_type: PhiType,
        builder: &mut FunctionBuilder,
    ) -> Result<PhiValue, PhiError> {
        match self {
            PhiExpr::NullRef => {
                let ssa = builder.ins().iconst(I64, 0);
                Ok(PhiValue::new(ssa, PhiType::NullRef))
            }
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
                let ssa = builder.ins().iconst(I64, *i);
                Ok(PhiValue::new(ssa, PhiType::Int64))
            }
            PhiExpr::Uint8(u) => {
                let ssa = builder.ins().iconst(I8, *u as i64);
                Ok(PhiValue::new(ssa, PhiType::Uint8))
            }
            PhiExpr::Uint16(u) => {
                let ssa = builder.ins().iconst(I16, *u as i64);
                Ok(PhiValue::new(ssa, PhiType::Uint16))
            }
            PhiExpr::Uint32(u) => {
                let ssa = builder.ins().iconst(I32, *u as i64);
                Ok(PhiValue::new(ssa, PhiType::Uint32))
            }
            PhiExpr::Uint64(u) => {
                let ssa = builder.ins().iconst(I64, *u as i64);
                Ok(PhiValue::new(ssa, PhiType::Uint64))
            }
            PhiExpr::String(string) => self.compile_string(
                compiler,
                module,
                symbols,
                return_type,
                builder,
                string.clone(),
            ),
            PhiExpr::Any(expr) => {
                let value = expr.compile_expr(
                    compiler,
                    module,
                    symbols,
                    return_type.clone(),
                    builder,
                )?;
                Ok(value)
            },
            PhiExpr::Write(expr) => self.compile_write(
                compiler,
                module,
                symbols,
                return_type,
                builder,
                expr.clone(),
            ),
            PhiExpr::Alloc(type_) => {
                let size = type_.size(compiler)?;
                let size = builder.ins().iconst(I64, size as i64);
                let ssa = call_phi_alloc(compiler, module, builder, size);
                Ok(PhiValue::new(
                    ssa,
                    PhiType::Ref(PointerData::new(Box::new(type_.clone()), AddressType::Heap)),
                ))
            }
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
                    type_.is(compiler, symbols, builder, value.type_decl.clone())?;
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
                        Ok(PhiValue::new(size, PhiType::Int64))
                    }
                    PhiType::Str => {
                        let array = builder.ins().stack_load(I64, var.slot, 0);
                        let len = call_phi_len_string(compiler, module, builder, array);
                        Ok(PhiValue::new(len, PhiType::Int64))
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
                        return_type.clone(),
                        builder,
                        func.clone(),
                        func.name.clone(),
                        args.clone(),
                    )
                } else if compiler.intrinsics.contains_key(string) {
                    let intrinsic = compiler.intrinsics.get(string).unwrap().clone();
                    self.compile_intrinsic_call(
                        compiler,
                        module,
                        symbols,
                        return_type.clone(),
                        builder,
                        intrinsic.clone(),
                        string.clone(),
                        args.clone(),
                    )
                } else {
                    return Err(PhiError::new(
                        format!("Function '{}' not found", string),
                        PhiErrorType::InvalidIdentifier,
                    ));
                }
            }
            PhiExpr::CallVirtual(string, method, args) => {
                let var = symbols.get_var(string)?.clone();
                match var.type_decl.clone() {
                    PhiType::Custom(class,type_args) => {
                        let mangled_name = generic_name_mangle(class.clone(),type_args.clone());
                        let function_name = format!("{}_{}", mangled_name, method);
                        let func = compiler.get_function(function_name)?.clone();
                        let mut new_args = vec![PhiExpr::Qualifier(string.clone())];
                        new_args.extend(args.clone());
                        self.compile_call(
                            compiler,
                            module,
                            symbols,
                            return_type.clone(),
                            builder,
                            func.clone(),
                            func.name.clone(),
                            new_args,
                        )
                    }
                    _ => Err(PhiError::new(
                        format!("Cannot call method on non-class variable '{}'", string),
                        PhiErrorType::InvalidOperation,
                    )),
                }
            }
            PhiExpr::Instance(string, type_args, args) => {
                if let Some(class) = compiler.modules.last().unwrap().classes.get(string) {
                    let class = class.clone();
                    let generic_class = class.pass_generics(compiler,module,type_args.clone());
                    let size = builder.ins().iconst(I64, generic_class.size(compiler)? as i64);
                    let ptr = call_phi_alloc(compiler,module,builder,size);
                    let mut offset: i64 = 0;
                    for (parameter, value) in generic_class.object.properties.iter().zip(args.iter()) {
                        let value = value.compile_expr(
                            compiler,
                            module,
                            symbols,
                            return_type.clone(),
                            builder,
                        )?;
                        parameter
                            .type_
                            .is(compiler, symbols, builder, value.type_decl.clone())?;
                        let addr = builder.ins().iadd_imm(ptr, offset);
                        builder.ins().store(MemFlags::new(), value.value, addr, 0);
                        offset += parameter.type_.size(compiler)? as i64;
                    }
                    println!("{:?}",compiler.modules.last().unwrap().functions);
                    Ok(PhiValue::new(ptr, PhiType::Custom(string.clone(), type_args.clone())))
                } else {
                    let enum_ = compiler.get_enum(string.to_string())?.clone();
                    let generic_enum = enum_.pass_generics(compiler,module,type_args.clone());
                    if args.len() != 1 {
                        return Err(PhiError::new(
                            format!(
                                "Enum '{}' takes 1 argument, but {} arguments were provided",
                                enum_.name,
                                args.len()
                            ),
                            PhiErrorType::InvalidArgument,
                        ));
                    }
                    let arg = &args[0];
                    let size = builder.ins().iconst(I64,generic_enum.size(compiler)? as i64);
                    let ptr = call_phi_alloc(compiler,module,builder,size);
                    let value =
                        arg.compile_expr(compiler, module, symbols, return_type.clone(), builder)?;
                    let enum_types: Vec<PhiType> =
                        enum_.object.properties.iter().map(|x| x.type_.clone()).collect();
                    let mut contains = false;
                    for enum_type in enum_types.iter() {
                        if enum_type.is(compiler, symbols, builder, value.type_decl.clone())? {
                            contains = true;
                            break;
                        }
                    }
                    if !contains {
                        return Err(PhiError::new(
                            format!(
                                "Enum '{}' does not contain type '{}'",
                                enum_.name,
                                value.type_decl.to_string()
                            ),
                            PhiErrorType::InvalidOperation,
                        ));
                    }
                    let index = enum_types
                        .iter()
                        .position(|x| x == &value.type_decl)
                        .unwrap() as i64;
                    let index_value = builder.ins().iconst(I8, index);
                    builder.ins().store(MemFlags::new(), value.value, ptr, 0);
                    builder.ins().store(
                        MemFlags::new(),
                        index_value,
                        ptr,
                        enum_.size(compiler)? as i32,
                    );
                    Ok(PhiValue::new(ptr, PhiType::Custom(string.clone(),type_args.clone())))
                }
            }
            PhiExpr::PropertyQualifier(name, property_name) => {
                let var = symbols.get_var(name)?.clone();
                match var.type_decl.clone() {
                    PhiType::Custom(class,type_args) => {
                        let mangled_name = generic_name_mangle(class.clone(),type_args.clone());
                        if let Some(class) = compiler.modules.last().unwrap().classes.get(&mangled_name) {
                            let ptr = builder.ins().stack_load(I64, var.slot, 0);
                            let mut offset = 0;
                            class.has_property(property_name.clone())?;
                            let type_ = class.get_property(property_name.clone());
                            for property in class.object.properties.iter() {
                                if property.name == *property_name {
                                    break;
                                }
                                offset += property.type_.size(compiler)? as i64;
                            }
                            let addr = builder.ins().iadd_imm(ptr, offset);
                            let value =
                                builder
                                    .ins()
                                    .load(type_.to_raw()?, MemFlags::new(), addr, 0);
                            Ok(PhiValue::new(value, type_))
                        } else if let Some(enum_) =
                            compiler.modules.last().unwrap().clone().enums.get(&mangled_name)
                        {
                            let ptr = builder.ins().stack_load(I64, var.slot, 0);
                            enum_.has_property(property_name.clone())?;
                            let type_ = enum_.get_property(property_name.clone());
                            let index = enum_.get_variant_index_by_name(property_name.clone());
                            let index_value = builder.ins().iconst(I8, index as i64);
                            let variant_value = builder.ins().load(
                                I8,
                                MemFlags::new(),
                                ptr,
                                enum_.size(compiler)? as i32,
                            );
                            let equals =
                                builder
                                    .ins()
                                    .icmp(IntCC::NotEqual, variant_value, index_value);
                            let name_value = self.compile_string(
                                compiler,
                                module,
                                symbols,
                                return_type.clone(),
                                builder,
                                name.clone(),
                            )?;
                            let enum_value = self.compile_string(
                                compiler,
                                module,
                                symbols,
                                return_type.clone(),
                                builder,
                                property_name.clone(),
                            )?;
                            let enum_name_value = self.compile_string(
                                compiler,
                                module,
                                symbols,
                                return_type.clone(),
                                builder,
                                enum_.name.clone(),
                            )?;
                            call_phi_throw_enum_error(
                                compiler,
                                module,
                                builder,
                                equals,
                                name_value.value,
                                enum_value.value,
                                enum_name_value.value,
                            );
                            let value =
                                builder.ins().load(type_.to_raw()?, MemFlags::new(), ptr, 0);
                            Ok(PhiValue::new(value, type_))
                        } else {
                            return Err(PhiError::new(
                                format!("Class '{}' does not exist", class),
                                PhiErrorType::InvalidOperation,
                            ));
                        }
                    }
                    _ => {
                        return Err(PhiError::new(
                            format!("Cannot access property of non-class variable '{}'", name),
                            PhiErrorType::InvalidOperation,
                        ));
                    }
                }
            }
            PhiExpr::Add(left, right) => {
                let left_value =
                    left.compile_expr(compiler, module, symbols, return_type.clone(), builder)?;
                let right_value =
                    right.compile_expr(compiler, module, symbols, return_type.clone(), builder)?;
                match (left_value.type_decl.clone(), right_value.type_decl.clone()) {
                    (PhiType::Int8, PhiType::Int8)
                    | (PhiType::Int16, PhiType::Int16)
                    | (PhiType::Int32, PhiType::Int32)
                    | (PhiType::Int64, PhiType::Int64) => {
                        let ssa = builder.ins().iadd(left_value.value, right_value.value);
                        Ok(PhiValue::new(ssa, left_value.type_decl.clone()))
                    }
                    (PhiType::Uint8, PhiType::Uint8)
                    | (PhiType::Uint16, PhiType::Uint16)
                    | (PhiType::Uint32, PhiType::Uint32)
                    | (PhiType::Uint64, PhiType::Uint64) => {
                        let ssa = builder.ins().iadd(left_value.value, right_value.value);
                        Ok(PhiValue::new(ssa, left_value.type_decl.clone()))
                    }
                    (PhiType::Float32, PhiType::Float32) => {
                        let ssa = builder.ins().fadd(left_value.value, right_value.value);
                        Ok(PhiValue::new(ssa, left_value.type_decl.clone()))
                    }
                    (PhiType::Float64, PhiType::Float64) => {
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
                    (PhiType::Int8, PhiType::Int8)
                    | (PhiType::Int16, PhiType::Int16)
                    | (PhiType::Int32, PhiType::Int32)
                    | (PhiType::Int64, PhiType::Int64) => {
                        let ssa = builder.ins().isub(left_value.value, right_value.value);
                        Ok(PhiValue::new(ssa, left_value.type_decl.clone()))
                    }
                    (PhiType::Uint8, PhiType::Uint8)
                    | (PhiType::Uint16, PhiType::Uint16)
                    | (PhiType::Uint32, PhiType::Uint32)
                    | (PhiType::Uint64, PhiType::Uint64) => {
                        let ssa = builder.ins().isub(left_value.value, right_value.value);
                        Ok(PhiValue::new(ssa, left_value.type_decl.clone()))
                    }
                    (PhiType::Float32, PhiType::Float32) => {
                        let ssa = builder.ins().fsub(left_value.value, right_value.value);
                        Ok(PhiValue::new(ssa, left_value.type_decl.clone()))
                    }
                    (PhiType::Float64, PhiType::Float64) => {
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
                    (PhiType::Int8, PhiType::Int8)
                    | (PhiType::Int16, PhiType::Int16)
                    | (PhiType::Int32, PhiType::Int32)
                    | (PhiType::Int64, PhiType::Int64) => {
                        let ssa = builder.ins().imul(left_value.value, right_value.value);
                        Ok(PhiValue::new(ssa, left_value.type_decl.clone()))
                    }
                    (PhiType::Uint8, PhiType::Uint8)
                    | (PhiType::Uint16, PhiType::Uint16)
                    | (PhiType::Uint32, PhiType::Uint32)
                    | (PhiType::Uint64, PhiType::Uint64) => {
                        let ssa = builder.ins().imul(left_value.value, right_value.value);
                        Ok(PhiValue::new(ssa, left_value.type_decl.clone()))
                    }
                    (PhiType::Float32, PhiType::Float32) => {
                        let ssa = builder.ins().fmul(left_value.value, right_value.value);
                        Ok(PhiValue::new(ssa, left_value.type_decl.clone()))
                    }
                    (PhiType::Float64, PhiType::Float64) => {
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
                    (PhiType::Int8, PhiType::Int8)
                    | (PhiType::Int16, PhiType::Int16)
                    | (PhiType::Int32, PhiType::Int32)
                    | (PhiType::Int64, PhiType::Int64) => {
                        let ssa = builder.ins().sdiv(left_value.value, right_value.value);
                        Ok(PhiValue::new(ssa, left_value.type_decl.clone()))
                    }
                    (PhiType::Uint8, PhiType::Uint8)
                    | (PhiType::Uint16, PhiType::Uint16)
                    | (PhiType::Uint32, PhiType::Uint32)
                    | (PhiType::Uint64, PhiType::Uint64) => {
                        let ssa = builder.ins().udiv(left_value.value, right_value.value);
                        Ok(PhiValue::new(ssa, left_value.type_decl.clone()))
                    }
                    (PhiType::Float32, PhiType::Float32) => {
                        let ssa = builder.ins().fdiv(left_value.value, right_value.value);
                        Ok(PhiValue::new(ssa, left_value.type_decl.clone()))
                    }
                    (PhiType::Float64, PhiType::Float64) => {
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
                    (PhiType::Int8, PhiType::Int8)
                    | (PhiType::Int16, PhiType::Int16)
                    | (PhiType::Int32, PhiType::Int32)
                    | (PhiType::Int64, PhiType::Int64) => {
                        let ssa = builder.ins().srem(left_value.value, right_value.value);
                        Ok(PhiValue::new(ssa, left_value.type_decl.clone()))
                    }
                    (PhiType::Uint8, PhiType::Uint8)
                    | (PhiType::Uint16, PhiType::Uint16)
                    | (PhiType::Uint32, PhiType::Uint32)
                    | (PhiType::Uint64, PhiType::Uint64) => {
                        let ssa = builder.ins().urem(left_value.value, right_value.value);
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
            PhiExpr::Gt(left, right) => {
                let left_value =
                    left.compile_expr(compiler, module, symbols, return_type.clone(), builder)?;
                let right_value =
                    right.compile_expr(compiler, module, symbols, return_type.clone(), builder)?;
                match (left_value.type_decl.clone(), right_value.type_decl.clone()) {
                    (PhiType::Float32, PhiType::Float32) | (PhiType::Float64, PhiType::Float64) => {
                        let ssa = builder.ins().fcmp(
                            FloatCC::GreaterThan,
                            left_value.value,
                            right_value.value,
                        );
                        Ok(PhiValue::new(ssa, PhiType::Bool))
                    }
                    (PhiType::Int8, PhiType::Int8)
                    | (PhiType::Int16, PhiType::Int16)
                    | (PhiType::Int32, PhiType::Int32)
                    | (PhiType::Int64, PhiType::Int64) => {
                        let ssa = builder.ins().icmp(
                            IntCC::SignedGreaterThan,
                            left_value.value,
                            right_value.value,
                        );
                        Ok(PhiValue::new(ssa, PhiType::Bool))
                    }
                    (PhiType::Uint8, PhiType::Uint8)
                    | (PhiType::Uint16, PhiType::Uint16)
                    | (PhiType::Uint32, PhiType::Uint32)
                    | (PhiType::Uint64, PhiType::Uint64) => {
                        let ssa = builder.ins().icmp(
                            IntCC::UnsignedGreaterThan,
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
                    (PhiType::Float32, PhiType::Float32) | (PhiType::Float64, PhiType::Float64) => {
                        let ssa = builder.ins().fcmp(
                            FloatCC::LessThan,
                            left_value.value,
                            right_value.value,
                        );
                        Ok(PhiValue::new(ssa, PhiType::Bool))
                    }
                    (PhiType::Int8, PhiType::Int8)
                    | (PhiType::Int16, PhiType::Int16)
                    | (PhiType::Int32, PhiType::Int32)
                    | (PhiType::Int64, PhiType::Int64) => {
                        let ssa = builder.ins().icmp(
                            IntCC::SignedLessThan,
                            left_value.value,
                            right_value.value,
                        );
                        Ok(PhiValue::new(ssa, PhiType::Bool))
                    }
                    (PhiType::Uint8, PhiType::Uint8)
                    | (PhiType::Uint16, PhiType::Uint16)
                    | (PhiType::Uint32, PhiType::Uint32)
                    | (PhiType::Uint64, PhiType::Uint64) => {
                        let ssa = builder.ins().icmp(
                            IntCC::UnsignedLessThan,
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
                    (PhiType::Float32, PhiType::Float32) | (PhiType::Float64, PhiType::Float64) => {
                        let ssa = builder.ins().fcmp(
                            FloatCC::GreaterThanOrEqual,
                            left_value.value,
                            right_value.value,
                        );
                        Ok(PhiValue::new(ssa, PhiType::Bool))
                    }
                    (PhiType::Int8, PhiType::Int8)
                    | (PhiType::Int16, PhiType::Int16)
                    | (PhiType::Int32, PhiType::Int32)
                    | (PhiType::Int64, PhiType::Int64) => {
                        let ssa = builder.ins().icmp(
                            IntCC::SignedGreaterThanOrEqual,
                            left_value.value,
                            right_value.value,
                        );
                        Ok(PhiValue::new(ssa, PhiType::Bool))
                    }
                    (PhiType::Uint8, PhiType::Uint8)
                    | (PhiType::Uint16, PhiType::Uint16)
                    | (PhiType::Uint32, PhiType::Uint32)
                    | (PhiType::Uint64, PhiType::Uint64) => {
                        let ssa = builder.ins().icmp(
                            IntCC::UnsignedGreaterThanOrEqual,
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
                    (PhiType::Float32, PhiType::Float32) | (PhiType::Float64, PhiType::Float64) => {
                        let ssa = builder.ins().fcmp(
                            FloatCC::LessThanOrEqual,
                            left_value.value,
                            right_value.value,
                        );
                        Ok(PhiValue::new(ssa, PhiType::Bool))
                    }
                    (PhiType::Int8, PhiType::Int8)
                    | (PhiType::Int16, PhiType::Int16)
                    | (PhiType::Int32, PhiType::Int32)
                    | (PhiType::Int64, PhiType::Int64) => {
                        let ssa = builder.ins().icmp(
                            IntCC::SignedLessThanOrEqual,
                            left_value.value,
                            right_value.value,
                        );
                        Ok(PhiValue::new(ssa, PhiType::Bool))
                    }
                    (PhiType::Uint8, PhiType::Uint8)
                    | (PhiType::Uint16, PhiType::Uint16)
                    | (PhiType::Uint32, PhiType::Uint32)
                    | (PhiType::Uint64, PhiType::Uint64) => {
                        let ssa = builder.ins().icmp(
                            IntCC::UnsignedLessThanOrEqual,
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
                if !left_value
                    .type_decl
                    .is(compiler, symbols, builder, right_value.type_decl.clone())?
                {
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
                if !left_value
                    .type_decl
                    .is(compiler, symbols, builder, right_value.type_decl.clone())?
                {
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
                if !left_value
                    .type_decl
                    .is(compiler, symbols, builder, right_value.type_decl.clone())?
                {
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
                if !left_value
                    .type_decl
                    .is(compiler, symbols, builder, right_value.type_decl.clone())?
                {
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
                if !left_value
                    .type_decl
                    .is(compiler, symbols, builder, right_value.type_decl.clone())?
                {
                    return Err(PhiError::new(
                        "Invalid types for or".to_string(),
                        PhiErrorType::InvalidOperation,
                    ));
                }
                let ssa = builder.ins().bxor(left_value.value, right_value.value);
                Ok(PhiValue::new(ssa, left_value.type_decl.clone()))
            }
            PhiExpr::Not(expr) => {
                let value =
                    expr.compile_expr(compiler, module, symbols, return_type.clone(), builder)?;
                let ssa = builder.ins().bnot(value.value);
                Ok(PhiValue::new(ssa, value.type_decl.clone()))
            }
        }
    }
}
