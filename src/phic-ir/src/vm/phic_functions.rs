
use cranelift::prelude::{AbiParam, FunctionBuilder, InstBuilder, Signature, Value, types::I64};
use cranelift_jit::JITModule;
use cranelift_module::{Linkage, Module};

use crate::vm::{mem::phic_heap::PhiCHeap, phic_module::PhiCModule};

pub extern "win64" fn phi_alloc(heap:*mut PhiCHeap,size: usize) -> *mut u8 {
    let heap = unsafe { &mut *heap };
    heap.alloc(size)
}
pub extern "win64" fn phi_dealloc(heap:*mut PhiCHeap,ptr: *mut u8) {
    let heap = unsafe { &mut *heap };
    heap.dealloc(ptr)
}
pub extern "win64" fn phi_in_bounds(index:usize,length:usize) {
    if index >= length {
        eprintln!("Index out of bounds: {}, {}", index, length);
        std::process::exit(1);
    }
}
pub fn call_phi_alloc(
    vm: &mut PhiCModule,
    jit:&mut JITModule,
    builder: &mut FunctionBuilder,
    size: Value,
) -> Value {
    let mut signature = Signature::new(jit.isa().default_call_conv());
    signature.params.push(AbiParam::new(I64));
    signature.params.push(AbiParam::new(I64));
    signature.returns.push(AbiParam::new(I64));
    let func = jit
        .declare_function("phi_alloc", Linkage::Import, &signature)
        .unwrap();
    let func_ref = jit.declare_func_in_func(func, builder.func);
    let heap_ptr = builder
        .ins()
        .iconst(I64, &mut vm.heap as *mut PhiCHeap as i64);
    let inst = builder.ins().call(func_ref, &[heap_ptr, size]);
    return builder.inst_results(inst)[0];
}
pub fn call_phi_dealloc(
    vm: &mut PhiCModule,
    jit:&mut JITModule,
    builder: &mut FunctionBuilder,
    ptr: Value,
) -> Value {
    let mut signature = Signature::new(jit.isa().default_call_conv());
    signature.params.push(AbiParam::new(I64));
    signature.params.push(AbiParam::new(I64));
    signature.returns.push(AbiParam::new(I64));
    let func = jit
        .declare_function("phi_dealloc", Linkage::Import, &signature)
        .unwrap();
    let func_ref = jit.declare_func_in_func(func, builder.func);
    let heap_ptr = builder
        .ins()
        .iconst(I64, &mut vm.heap as *mut PhiCHeap as i64);
    let inst = builder.ins().call(func_ref, &[heap_ptr, ptr]);
    return builder.inst_results(inst)[0];
}
pub fn call_phi_in_bounds(jit:&mut JITModule,builder: &mut FunctionBuilder,index:Value,length:Value){
    let mut signature = Signature::new(jit.isa().default_call_conv());
    signature.params.push(AbiParam::new(I64));
    signature.params.push(AbiParam::new(I64));
    let func = jit
        .declare_function("phi_in_bounds", Linkage::Import, &signature)
        .unwrap();
    let func_ref = jit.declare_func_in_func(func, builder.func);
    builder.ins().call(func_ref, &[index, length]);
}