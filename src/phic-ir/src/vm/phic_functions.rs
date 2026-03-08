
use cranelift::prelude::{AbiParam, FunctionBuilder, InstBuilder, Signature, Value, types::I64};
use cranelift_jit::JITModule;
use cranelift_module::{Linkage, Module};

pub extern "win64" fn phi_print(char:i16) {
    print!("{}", char as u8 as char)
}
pub extern "win64" fn phi_in_bounds(index:usize,length:usize) {
    if index >= length {
        eprintln!("Index out of bounds: {}, {}", index, length);
        std::process::exit(1);
    }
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