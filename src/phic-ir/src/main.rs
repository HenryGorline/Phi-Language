use std::mem::transmute;
use phic_ir::{types::phic_type::PhiCType, vm::{phic_instruction::PhiCInstruction, phic_segment::PhiCSegment, phic_vm::{PhiCVM, initialize_phi_module}}};



pub fn main() {
    let mut module = initialize_phi_module();
    let mut vm = PhiCVM::new();
    vm.define_function(&mut module,"A",&[],&[PhiCType::Int64],PhiCSegment::new(&[
        PhiCInstruction::Slot("abx",16),
        PhiCInstruction::Slot("acx",16),
        PhiCInstruction::LoadInt64("abx",10),
        PhiCInstruction::LoadInt64("abx",15),
        PhiCInstruction::Swap("abx","acx"),
        PhiCInstruction::Return("abx")
    ]));
    module.finalize_definitions().unwrap();
    let func = module.get_finalized_function(vm.function_ids.get("A").unwrap().clone());
    let transmute : fn() -> i32 = unsafe{transmute(func)};
    println!("{}",transmute());
}