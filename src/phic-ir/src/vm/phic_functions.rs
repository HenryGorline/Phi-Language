
use cranelift::prelude::{AbiParam, FunctionBuilder, InstBuilder, Signature, Value, types::I64};
use cranelift_jit::JITModule;
use cranelift_module::{Linkage, Module};
use crate::vm::mem::phic_heap::PhiCHeap;

pub extern "win64" fn phi_alloc(heap:*mut PhiCHeap, size:usize) -> i64 {
    let heap = unsafe { &mut *heap };
    heap.alloc(size) as i64
}
pub extern "win64" fn phi_dealloc(heap:*mut PhiCHeap, ptr:*mut u8) {
    let heap = unsafe { &mut *heap };
    heap.dealloc(ptr)
}
pub extern "win64" fn phi_print(char:i16) {
    print!("{}", char as u8 as char)
}
pub extern "win64" fn phi_in_bounds(index:usize,length:usize) {
    if index >= length {
        eprintln!("Index out of bounds: {}, {}", index, length);
        std::process::exit(1);
    }
}
pub fn call_phi_alloc(jit:&mut JITModule,builder: &mut FunctionBuilder,heap:Value,size:Value) -> Value{
    let mut signature = Signature::new(jit.isa().default_call_conv());
    signature.params.push(AbiParam::new(I64));
    signature.params.push(AbiParam::new(I64));
    signature.returns.push(AbiParam::new(I64));
    let func = jit
        .declare_function("phi_alloc", Linkage::Import, &signature)
        .unwrap();
    let func_ref = jit.declare_func_in_func(func, builder.func);
    let inst = builder.ins().call(func_ref, &[heap, size]);
    builder.inst_results(inst)[0]
}
pub fn call_phi_dealloc(jit:&mut JITModule,builder: &mut FunctionBuilder,heap:Value,ptr:Value){
    let mut signature = Signature::new(jit.isa().default_call_conv());
    signature.params.push(AbiParam::new(I64));
    signature.params.push(AbiParam::new(I64));
    let func = jit
        .declare_function("phi_dealloc", Linkage::Import, &signature)
        .unwrap();
    let func_ref = jit.declare_func_in_func(func, builder.func);
    builder.ins().call(func_ref, &[heap, ptr]);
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