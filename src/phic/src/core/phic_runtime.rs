use std::alloc::Layout;
use cranelift::prelude::{settings, Configurable};
use cranelift_jit::{JITBuilder, JITModule};
use cranelift_module::default_libcall_names;
use crate::mem::phic_mem_handle::{PhiCHandleType, PhiCMemHandle};
use crate::mem::phic_mem_heap::PhiCMemHeap;
use crate::mem::phic_mem_layout::PhiCDirectLayout;

pub fn initialize_phi_module() -> JITModule {
    let mut flag_builder = settings::builder();
    flag_builder.set("use_colocated_libcalls", "false").unwrap();
    flag_builder.set("is_pic", "false").unwrap();
    let isa_builder = cranelift_native::builder().unwrap_or_else(|msg| {
        panic!("Host machine is not supported: {}", msg);
    });
    let isa = isa_builder
        .finish(settings::Flags::new(flag_builder))
        .unwrap();
    let builder = JITBuilder::with_isa(isa, default_libcall_names());
    JITModule::new(builder)
}
#[unsafe(no_mangle)]
pub extern "C" fn phi_alloc(heap : *mut PhiCMemHeap, size: i64) -> *mut i64{
    let heap = unsafe { &mut *heap };
    let alloc_size = if size <= 0 { 1 } else { size as usize };
    let handle = heap.alloc(PhiCDirectLayout::new(alloc_size),PhiCHandleType::Default).unwrap();
    handle.ptr as *mut i64
}
#[unsafe(no_mangle)]
pub extern "C" fn phi_dealloc(heap: *mut PhiCMemHeap, ptr: *mut i64) {
    let heap = unsafe { &mut *heap };
    heap.dealloc(PhiCMemHandle::new(ptr as *mut u8,PhiCHandleType::Default)).unwrap()
}