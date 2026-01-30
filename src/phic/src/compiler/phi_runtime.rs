use std::alloc::Layout;
use std::ffi::CStr;
use std::ptr::NonNull;

use colorized::{Colors, colorize_println};
use cranelift::prelude::types::{I8, I64};
use cranelift::prelude::{AbiParam, FunctionBuilder, InstBuilder};
use cranelift::prelude::{Signature, Value};
use cranelift_module::{Linkage, Module};
use cranelift_jit::JITModule;
use crate::compiler::phi_compiler::PhiCompiler;
use crate::mem::phi_heap::PhiHeap;
#[unsafe(no_mangle)]
pub extern "C" fn phi_alloc(heap: *mut PhiHeap, size: i64) -> *mut i64 {
    let heap = unsafe { &mut *heap };
    let ptr = heap.alloc_layout(Layout::from_size_align(size as usize, 1).unwrap());
    ptr.as_ptr() as *mut i64
}
#[unsafe(no_mangle)]
pub extern "C" fn phi_reference(heap: *mut PhiHeap, ptr: *mut i64) {
    let heap = unsafe { &mut *heap };
    unsafe {
        heap.add_ref(NonNull::new_unchecked(ptr as *mut u8));
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn phi_release(heap: *mut PhiHeap, ptr: *mut i64) {
    let heap = unsafe { &mut *heap };
    unsafe { heap.release(NonNull::new_unchecked(ptr as *mut u8)) };
}
#[unsafe(no_mangle)]
pub extern "C" fn phi_copy(ptr1: *mut i64,ptr2: *mut i64) {
    unsafe {
        std::ptr::copy(ptr1, ptr2, 1);
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn phi_concat_string(heap: *mut PhiHeap, ptr1: *mut i64, ptr2: *mut i64) -> *mut i64 {
    unsafe {
        let s1 = CStr::from_ptr(ptr1 as *const i8).to_bytes();
        let s2 = CStr::from_ptr(ptr2 as *const i8).to_bytes();
        let total_len = s1.len() + s2.len() + 1;
        let layout = Layout::from_size_align(total_len, 1).unwrap();
        let heap = &mut *heap;
        let ptr = heap.alloc_layout(layout).as_ptr() as *mut u8;
        std::ptr::copy_nonoverlapping(s1.as_ptr(), ptr, s1.len());
        std::ptr::copy_nonoverlapping(s2.as_ptr(), ptr.add(s1.len()), s2.len());
        std::ptr::write(ptr.add(s1.len() + s2.len()), 0);
        ptr as *mut i64
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn phi_len_string(ptr: *mut i64) -> i64 {
    unsafe {
        let ptr = CStr::from_ptr(ptr as *const i8);
        ptr.to_str().unwrap().len() as i64
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn phi_bounds(index: i64, len: i64) {
    if index < 0 || index >= len {
        colorize_println(
            format!("Index out of bounds: {}, {}", index, len).as_str(),
            Colors::RedFg,
        );
        std::process::exit(1);
    }
}
#[unsafe(no_mangle)]

pub extern "C" fn phi_throw(msg: *mut i64) {
    unsafe {
        let msg = CStr::from_ptr(msg as *const i8);
        colorize_println(msg.to_str().unwrap(), Colors::RedFg);
        std::process::exit(1);
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn phi_throw_enum_error(cond: i8,string:*mut i64,enum_name:*mut i64,enum_value:*mut i64) {
    unsafe {
        let string = CStr::from_ptr(string as *const i8);
        let enum_name = CStr::from_ptr(enum_name as *const i8);
        let enum_value = CStr::from_ptr(enum_value as *const i8);
        if cond != 0 {
            colorize_println(format!("Cannot access '{}' of enum variable '{}' with runtime type '{}'",string.to_str().unwrap(),enum_name.to_str().unwrap(),enum_value.to_str().unwrap()),Colors::RedFg);
            std::process::exit(1);
        }
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn phi_write_bool(heap:*mut PhiHeap,value:bool) -> *mut i64 {
    unsafe {
        let heap = &mut *heap;
        if value{
            let ptr = phi_alloc(heap,5);
            let string = "true";
            for i in 0..4 {
                std::ptr::write((ptr as *mut u8).add(i), string.as_bytes()[i]);
            }
            std::ptr::write((ptr as *mut u8).add(4), 0);
            ptr
        } else {
            let ptr = phi_alloc(heap,6);
            let string = "false";
            for i in 0..5 {
                std::ptr::write((ptr as *mut u8).add(i), string.as_bytes()[i]);
            }
            std::ptr::write((ptr as *mut u8).add(5), 0);
            ptr
        }
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn phi_write_byte(heap:*mut PhiHeap,value:i8) -> *mut i64 {
    unsafe {
        let heap = &mut *heap;
        let string = format!("0x{:02x}",value);
        let len = string.len();
        let ptr = phi_alloc(heap,len as i64 + 1);
        for i in 0..len {
            std::ptr::write((ptr as *mut u8).add(i), string.as_bytes()[i]);
        }
        std::ptr::write((ptr as *mut u8).add(len), 0);
        ptr
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn phi_write_char(heap:*mut PhiHeap,value:i8) -> *mut i64 {
    unsafe {
        let heap = &mut *heap;
        let ptr = phi_alloc(heap,2);
        std::ptr::write((ptr as *mut u8).add(0), value as u8);
        std::ptr::write((ptr as *mut u8).add(1), 0);
        ptr
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn phi_write_float(heap:*mut PhiHeap,value:f64) -> *mut i64 {
    unsafe {
        let heap = &mut *heap;
        let string = format!("{}",value);
        let len = string.len();
        let ptr = phi_alloc(heap,len as i64 + 1);
        for i in 0..len {
            std::ptr::write((ptr as *mut u8).add(i), string.as_bytes()[i]);
        }
        std::ptr::write((ptr as *mut u8).add(len), 0);
        ptr
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn phi_write_int(heap:*mut PhiHeap,value:i64) -> *mut i64 {
    unsafe {
        let heap = &mut *heap;
        let string = format!("{}",value);
        let len = string.len();
        let ptr = phi_alloc(heap,len as i64 + 1);
        for i in 0..len {
            std::ptr::write((ptr as *mut u8).add(i), string.as_bytes()[i]);
        }
        std::ptr::write((ptr as *mut u8).add(len), 0);
        ptr
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn phi_print_out(ptr: *mut i64) {
    unsafe {
        let ptr = CStr::from_ptr(ptr as *const i8);
        colorize_println(ptr.to_str().unwrap(), Colors::BrightWhiteFg);
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn phi_print_err(ptr: *mut i64) {
    unsafe {
        let ptr = CStr::from_ptr(ptr as *const i8);
        colorize_println(ptr.to_str().unwrap(), Colors::RedFg);
    }
}
#[unsafe(no_mangle)]
pub extern "C" fn phi_print_log(ptr: *mut i64) {
    unsafe {
        let ptr = CStr::from_ptr(ptr as *const i8);
        colorize_println(ptr.to_str().unwrap(), Colors::BrightBlackFg);
    }
}
pub fn call_phi_alloc(
    compiler: &mut PhiCompiler,
    module: &mut JITModule,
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
pub fn call_phi_reference(compiler: &mut PhiCompiler,module: &mut JITModule, builder: &mut FunctionBuilder, ptr: Value) {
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
pub fn call_phi_release(compiler: &mut PhiCompiler, module: &mut JITModule, builder: &mut FunctionBuilder, ptr: Value) {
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
pub fn call_phi_copy(module: &mut JITModule, builder: &mut FunctionBuilder, ptr1: Value, ptr2: Value) {
    let mut signature = Signature::new(module.isa().default_call_conv());
    signature.params.push(AbiParam::new(I64));
    signature.params.push(AbiParam::new(I64));
    let func = module
        .declare_function("phi_copy", Linkage::Import, &signature)
        .unwrap();
    let func_ref = module.declare_func_in_func(func, builder.func);
    builder.ins().call(func_ref, &[ptr1, ptr2]);
}
pub fn call_phi_concat_string(
    compiler: &mut PhiCompiler,
    module: &mut JITModule,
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
pub fn call_phi_len_string(compiler: &mut PhiCompiler, module:&mut JITModule, builder: &mut FunctionBuilder,ptr: Value) -> Value {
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
    module: &mut JITModule,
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
pub fn call_phi_throw(compiler: &mut PhiCompiler, module:&mut JITModule, builder: &mut FunctionBuilder, msg: Value) {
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
    module: &mut JITModule,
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
    module: &mut JITModule,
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
pub fn call_phi_write_byte(
    compiler: &mut PhiCompiler,
    module: &mut JITModule,
    builder: &mut FunctionBuilder,
    value: Value,
) -> Value {
    let mut signature = Signature::new(module.isa().default_call_conv());
    signature.params.push(AbiParam::new(I64));
    signature.params.push(AbiParam::new(I8));
    signature.returns.push(AbiParam::new(I64));
    let func = module
        .declare_function("phi_write_byte", Linkage::Import, &signature)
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
    module: &mut JITModule,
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
    module: &mut JITModule,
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
    module: &mut JITModule,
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