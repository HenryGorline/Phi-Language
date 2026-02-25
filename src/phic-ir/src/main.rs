use std::mem::transmute;
use indexmap::IndexMap;
use phic_ir::{vm::{phic_instruction::PhiCInstruction, phic_segment::PhiCSegment, phic_vm::{PhiCVM, initialize_phi_module}}};
use phic_ir::vm::types::phic_type_decl::PhiCIRType;

pub fn main() {
    let mut module = initialize_phi_module();
    let mut vm = PhiCVM::new();
    let segment = PhiCSegment::new(vec![
        PhiCInstruction::Alloc(PhiCIRType::Int32,1),
        PhiCInstruction::Var("ptr"),
        PhiCInstruction::PushInt32(10),
        PhiCInstruction::Get("ptr"),
        PhiCInstruction::Store,
        PhiCInstruction::Get("ptr"),
        PhiCInstruction::Load,
        PhiCInstruction::Get("ptr"),
        PhiCInstruction::Free,
        PhiCInstruction::Return
    ]);
    vm.declare_function(&mut module,"A",IndexMap::new(),vec![PhiCIRType::Int32],segment);
    module.finalize_definitions().unwrap();
    let func = module.get_finalized_function(vm.function_ids.get("A").unwrap().clone());
    let transmute : fn() -> i32 = unsafe{transmute(func)};
    println!("{}",transmute());
}