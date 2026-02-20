use std::mem::transmute;
use phic_ir::{types::phic_type::PhiCType, vm::{ir::phic_identifier::PhiCIdentifier, mem::phic_mem_type::PhiCMemType, phic_instruction::PhiCInstruction, phic_segment::PhiCSegment, phic_vm::{PhiCVM, initialize_phi_module}}};



pub fn main() {
    let mut module = initialize_phi_module();
    let mut vm = PhiCVM::new();
    let segment = PhiCSegment::new(&[

        PhiCInstruction::LoadInt64(1),
        PhiCInstruction::Slot(PhiCIdentifier::from_string("x"),8),
        PhiCInstruction::Mov(PhiCMemType::Stack,PhiCMemType::Slot(PhiCIdentifier::from_string("x"))),
        PhiCInstruction::Return(PhiCMemType::Slot(PhiCIdentifier::from_string("x"))),
    ]);
    vm.define_function(&mut module,PhiCIdentifier::from_string("A"),&[],&[PhiCType::Int64,PhiCType::Int64],segment);
    module.finalize_definitions().unwrap();
    let func = module.get_finalized_function(vm.function_ids.get(&PhiCIdentifier::from_string("A")).unwrap().clone());
    let transmute : fn() -> i32 = unsafe{transmute(func)};
    println!("{}",transmute());
}