use std::alloc::Layout;
use std::ffi::CStr;
use std::ptr::NonNull;
use phic::colorized::{colorize_println, Colors};
use phic::mem::phi_heap::PhiHeap;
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