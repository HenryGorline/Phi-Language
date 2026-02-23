
use cranelift::prelude::{AbiParam, FunctionBuilder, InstBuilder, Signature, Value, types::I64};
use cranelift_jit::JITModule;
use cranelift_module::{Linkage, Module};

use crate::vm::{mem::phic_heap::PhiCHeap, phic_vm::PhiCVM};

pub extern "win64" fn phi_alloc(heap:*mut PhiCHeap,size: usize) -> *mut u8 {
    let heap = unsafe { &mut *heap };
    heap.alloc(size)
}
pub extern "win64" fn phi_dealloc(heap:*mut PhiCHeap,ptr: *mut u8) {
    let heap = unsafe { &mut *heap };
    heap.dealloc(ptr)
}
