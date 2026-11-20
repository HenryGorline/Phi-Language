use std::alloc::Layout;
use cranelift::codegen::isa::CallConv;
use cranelift::frontend::FunctionBuilder;
use cranelift::prelude::{settings, Configurable, Value, Signature, AbiParam, InstBuilder};
use cranelift::prelude::types::{I64, I8};
use cranelift_jit::{JITBuilder, JITModule};
use cranelift_module::{default_libcall_names, Module, Linkage};
use crate::core::phic_compiler::PhiCCompiler;
use crate::core::value::object::phic_field::PhiCField;
use crate::core::value::phic_type::PhiCType;
use crate::mem::phic_mem_handle::{PhiCHandleType, PhiCMemHandle};
use crate::mem::phic_mem_heap::PhiCMemHeap;
use crate::mem::phic_mem_layout::PhiCDirectLayout;

pub fn register_jit() -> JITModule {
    let mut flag_builder = settings::builder();
    flag_builder.set("use_colocated_libcalls", "false").unwrap();
    flag_builder.set("is_pic", "false").unwrap();
    let isa_builder = cranelift_native::builder().unwrap_or_else(|msg| {
        panic!("Host machine is not supported: {}", msg);
    });
    let isa = isa_builder
        .finish(settings::Flags::new(flag_builder))
        .unwrap();
    let mut builder = JITBuilder::with_isa(isa, default_libcall_names());
    register_jit_functions(&mut builder);
    JITModule::new(builder)
}
pub fn register_jit_functions(builder:&mut JITBuilder){
    builder.symbol("phi_c_alloc",phi_c_alloc as *const u8);
    builder.symbol("phi_c_dealloc",phi_c_dealloc as *const u8);
    builder.symbol("phi_c_get_field_variant",phi_c_get_field_variant as *const u8);
}
#[unsafe(no_mangle)]
pub extern "C" fn phi_c_alloc(heap : *mut PhiCMemHeap, size: i64) -> *mut i64{
    let heap = unsafe { &mut *heap };
    let alloc_size = if size <= 0 { 1 } else { size as usize };
    let handle = heap.alloc(PhiCDirectLayout::new(alloc_size),PhiCHandleType::Default).unwrap();
    handle.ptr as *mut i64
}
pub fn call_phi_c_alloc(
    compiler: &mut PhiCCompiler,
    module: &mut JITModule,
    builder: &mut FunctionBuilder,
    size: Value,
) -> Value {
    let mut signature = Signature::new(CallConv::WindowsFastcall);
    signature.params.push(AbiParam::new(I64));
    signature.params.push(AbiParam::new(I64));
    signature.returns.push(AbiParam::new(I64));
    let func = module
        .declare_function("phi_c_alloc", Linkage::Import, &signature)
        .unwrap();
    let func_ref = module.declare_func_in_func(func, builder.func);
    let heap_ptr = builder
        .ins()
        .iconst(I64, &mut compiler.heap as *mut PhiCMemHeap as i64);
    let inst = builder.ins().call(func_ref, &[heap_ptr, size]);
    builder.inst_results(inst)[0]
}
#[unsafe(no_mangle)]
pub extern "C" fn phi_c_dealloc(heap: *mut PhiCMemHeap, ptr: *mut i64) {
    let heap = unsafe { &mut *heap };
    heap.dealloc(PhiCMemHandle::new(ptr as *mut u8,PhiCHandleType::Default)).unwrap()
}
pub fn call_phi_c_dealloc(compiler: &mut PhiCCompiler, module: &mut JITModule, builder: &mut FunctionBuilder, ptr: Value) {
    let mut signature = Signature::new(CallConv::WindowsFastcall);
    signature.params.push(AbiParam::new(I64));
    signature.params.push(AbiParam::new(I64));
    let func = module
        .declare_function("phi_c_dealloc", Linkage::Import, &signature)
        .unwrap();
    let func_ref = module.declare_func_in_func(func, builder.func);
    let heap_ptr = builder
        .ins()
        .iconst(I64, &mut compiler.heap as *mut PhiCMemHeap as i64);
    builder.ins().call(func_ref, &[heap_ptr, ptr]);
}
#[unsafe(no_mangle)]
pub extern "C" fn phi_c_get_field_variant(field:*mut PhiCField, index: i8) -> PhiCType{
    let field = unsafe { &mut *field };
    let properties = field.variants.values().map(|x| x.clone()).collect::<Vec<PhiCType>>();
    let property = properties.get(index as usize).unwrap();
    property.clone()
}
pub fn call_phi_c_get_field_variant(compiler: &mut PhiCCompiler, module: &mut JITModule, builder: &mut FunctionBuilder, field:Value, index: Value) {
    let mut signature = Signature::new(CallConv::WindowsFastcall);
    signature.params.push(AbiParam::new(I64));
    signature.params.push(AbiParam::new(I8));
        signature.returns.push(AbiParam::new(I64));
    let func = module
        .declare_function("phi_c_get_field_variant", Linkage::Import, &signature)
        .unwrap();
    let func_ref = module.declare_func_in_func(func, builder.func);
    builder.ins().call(func_ref, &[field, index]);
}