use std::alloc::Layout;
use std::ffi::CStr;
use std::ptr::NonNull;

use colorized::{Colors, colorize_println};
use cranelift::prelude::types::{I8, I64};
use cranelift::prelude::{AbiParam, FunctionBuilder, InstBuilder};
use cranelift::prelude::{Signature, Value};
use cranelift_module::{Linkage, Module};
use cranelift_object::ObjectModule;
use crate::compiler::compiler::PhiCompiler;
use crate::mem::phi_heap::PhiHeap;

pub fn call_phi_alloc(
    compiler: &mut PhiCompiler,
    module: &mut ObjectModule,
    builder: &mut FunctionBuilder,
    size: Value,
) -> Value {
    let mut signature = Signature::new(module.isa().default_call_conv());
    signature.params.push(AbiParam::new(I64));
    signature.params.push(AbiParam::new(I64));
    signature.returns.push(AbiParam::new(I64));
    let func = module
        .declare_function("phi_alloc", Linkage::Import, &signature)
        .unwrap();
    let func_ref = module.declare_func_in_func(func, builder.func);
    let heap_ptr = builder
        .ins()
        .iconst(I64, &mut compiler.heap as *mut PhiHeap as i64);
    let inst = builder.ins().call(func_ref, &[heap_ptr, size]);
    return builder.inst_results(inst)[0];
}
pub fn call_phi_reference(compiler: &mut PhiCompiler,module: &mut ObjectModule, builder: &mut FunctionBuilder, ptr: Value) {
    let mut signature = Signature::new(module.isa().default_call_conv());
    signature.params.push(AbiParam::new(I64));
    signature.params.push(AbiParam::new(I64));
    let func = module
        .declare_function("phi_reference", Linkage::Import, &signature)
        .unwrap();
    let func_ref = module.declare_func_in_func(func, builder.func);
    let heap_ptr = builder
        .ins()
        .iconst(I64, &mut compiler.heap as *mut PhiHeap as i64);
    builder.ins().call(func_ref, &[heap_ptr, ptr]);
}
pub fn call_phi_release(compiler: &mut PhiCompiler, module: &mut ObjectModule, builder: &mut FunctionBuilder, ptr: Value) {
    let mut signature = Signature::new(module.isa().default_call_conv());
    signature.params.push(AbiParam::new(I64));
    signature.params.push(AbiParam::new(I64));
    let func = module
        .declare_function("phi_release", Linkage::Import, &signature)
        .unwrap();
    let func_ref = module.declare_func_in_func(func, builder.func);
    let heap_ptr = builder
        .ins()
        .iconst(I64, &mut compiler.heap as *mut PhiHeap as i64);
    builder.ins().call(func_ref, &[heap_ptr, ptr]);
}
pub fn call_phi_concat_string(
    compiler: &mut PhiCompiler,
    module: &mut ObjectModule,
    builder: &mut FunctionBuilder,
    a: Value,
    b: Value,
) -> Value {
    let mut signature = Signature::new(module.isa().default_call_conv());
    signature.params.push(AbiParam::new(I64));
    signature.params.push(AbiParam::new(I64));
    signature.params.push(AbiParam::new(I64));
    signature.returns.push(AbiParam::new(I64));
    let func = module
        .declare_function("phi_concat_string", Linkage::Import, &signature)
        .unwrap();
    let func_ref = module.declare_func_in_func(func, builder.func);
    let heap = builder
        .ins()
        .iconst(I64, &mut compiler.heap as *mut PhiHeap as i64);
    let inst = builder.ins().call(func_ref, &[heap, a, b]);
    return builder.inst_results(inst)[0];
}
pub fn call_phi_len_string(compiler: &mut PhiCompiler, module:&mut ObjectModule, builder: &mut FunctionBuilder,ptr: Value) -> Value {
    let mut signature = Signature::new(module.isa().default_call_conv());
    signature.params.push(AbiParam::new(I64));
    signature.returns.push(AbiParam::new(I64));
    let func = module
        .declare_function("phi_len_string", Linkage::Import, &signature)
        .unwrap();
    let func_ref = module.declare_func_in_func(func, builder.func);
    let inst = builder.ins().call(func_ref, &[ptr]);
    return builder.inst_results(inst)[0];
}
pub fn call_phi_bounds(
    compiler: &mut PhiCompiler,
    module: &mut ObjectModule,
    builder: &mut FunctionBuilder,
    index: Value,
    len: Value,
) {
    let mut signature = Signature::new(module.isa().default_call_conv());
    signature.params.push(AbiParam::new(I64));
    signature.params.push(AbiParam::new(I64));
    let func = module
        .declare_function("phi_bounds", Linkage::Import, &signature)
        .unwrap();
    let func_ref = module.declare_func_in_func(func, builder.func);
    builder.ins().call(func_ref, &[index, len]);
}
pub fn call_phi_throw(compiler: &mut PhiCompiler, module:&mut ObjectModule, builder: &mut FunctionBuilder, msg: Value) {
    let mut signature = Signature::new(module.isa().default_call_conv());
    signature.params.push(AbiParam::new(I64));
    let func = module
        .declare_function("phi_throw", Linkage::Import, &signature)
        .unwrap();
    let func_ref = module.declare_func_in_func(func, builder.func);
    builder.ins().call(func_ref, &[msg]);
}
pub fn call_phi_throw_enum_error(
    compiler: &mut PhiCompiler,
    module: &mut ObjectModule,
    builder: &mut FunctionBuilder,
    cond: Value,
    string_ptr : Value,
    enum_name_ptr : Value,
    enum_value_ptr : Value,
) {
    let mut signature = Signature::new(module.isa().default_call_conv());
    signature.params.push(AbiParam::new(I8));
    signature.params.push(AbiParam::new(I64));
    signature.params.push(AbiParam::new(I64));
    signature.params.push(AbiParam::new(I64));
    let func = module
        .declare_function("phi_throw_enum_error", Linkage::Import, &signature)
        .unwrap();
    let func_ref = module.declare_func_in_func(func, builder.func);
    builder.ins().call(func_ref, &[cond,string_ptr,enum_name_ptr,enum_value_ptr]);
}
pub fn call_phi_write_bool(
    compiler: &mut PhiCompiler,
    module: &mut ObjectModule,
    builder: &mut FunctionBuilder,
    value: Value,
) -> Value {
    let mut signature = Signature::new(module.isa().default_call_conv());
    signature.params.push(AbiParam::new(I64));
    signature.params.push(AbiParam::new(I8));
    signature.returns.push(AbiParam::new(I64));
    let func = module
        .declare_function("phi_write_bool", Linkage::Import, &signature)
        .unwrap();
    let func_ref = module.declare_func_in_func(func, builder.func);
    let heap_ptr = builder
        .ins()
        .iconst(I64, &mut compiler.heap as *mut PhiHeap as i64);
    let inst = builder.ins().call(func_ref, &[heap_ptr, value]);
    return builder.inst_results(inst)[0];
}
pub fn call_phi_write_char(
    compiler: &mut PhiCompiler,
    module: &mut ObjectModule,
    builder: &mut FunctionBuilder,
    value: Value,
) -> Value {
    let mut signature = Signature::new(module.isa().default_call_conv());
    signature.params.push(AbiParam::new(I64));
    signature.params.push(AbiParam::new(I8));
    signature.returns.push(AbiParam::new(I64));
    let func = module
        .declare_function("phi_write_char", Linkage::Import, &signature)
        .unwrap();
    let func_ref = module.declare_func_in_func(func, builder.func);
    let heap_ptr = builder
        .ins()
        .iconst(I64, &mut compiler.heap as *mut PhiHeap as i64);
    let inst = builder.ins().call(func_ref, &[heap_ptr, value]);
    return builder.inst_results(inst)[0];
}
pub fn call_phi_write_float(
    compiler: &mut PhiCompiler,
    module: &mut ObjectModule,
    builder: &mut FunctionBuilder,
    value: Value,
) -> Value {
    let mut signature = Signature::new(module.isa().default_call_conv());
    signature.params.push(AbiParam::new(I64));
    signature.params.push(AbiParam::new(cranelift::prelude::types::F64));
    signature.returns.push(AbiParam::new(I64));
    let func = module
        .declare_function("phi_write_float", Linkage::Import, &signature)
        .unwrap();
    let func_ref = module.declare_func_in_func(func, builder.func);
    let heap_ptr = builder
        .ins()
        .iconst(I64, &mut compiler.heap as *mut PhiHeap as i64);
    let inst = builder.ins().call(func_ref, &[heap_ptr, value]);
    return builder.inst_results(inst)[0];
}
pub fn call_phi_write_int(
    compiler: &mut PhiCompiler,
    module: &mut ObjectModule,
    builder: &mut FunctionBuilder,
    value: Value,
) -> Value {
    let mut signature = Signature::new(module.isa().default_call_conv());
    signature.params.push(AbiParam::new(I64));
    signature.params.push(AbiParam::new(I64));
    signature.returns.push(AbiParam::new(I64));
    let func = module
        .declare_function("phi_write_int", Linkage::Import, &signature)
        .unwrap();
    let func_ref = module.declare_func_in_func(func, builder.func);
    let heap_ptr = builder
        .ins()
        .iconst(I64, &mut compiler.heap as *mut PhiHeap as i64);
    let inst = builder.ins().call(func_ref, &[heap_ptr, value]);
    return builder.inst_results(inst)[0];
}

pub fn phi_print_out(ptr: *mut i64) {
    unsafe {
        let ptr = CStr::from_ptr(ptr as *const i8);
        colorize_println(ptr.to_str().unwrap(), Colors::BrightWhiteFg);
    }
}
pub fn phi_print_err(ptr: *mut i64) {
    unsafe {
        let ptr = CStr::from_ptr(ptr as *const i8);
        colorize_println(ptr.to_str().unwrap(), Colors::RedFg);
    }
}