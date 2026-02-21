use std::mem::transmute;
use phic_ir::{types::phic_type::PhiCType, vm::{ir::phic_identifier::PhiCIdentifier, mem::phic_mem_type::PhiCMemType, phic_instruction::PhiCInstruction, phic_segment::PhiCSegment, phic_vm::{PhiCVM, initialize_phi_module}}};



pub fn main() {
    let mut module = initialize_phi_module();
    let mut vm = PhiCVM::new();
    let ins = &[

        PhiCInstruction::LoadInt64(1),
        PhiCInstruction::Slot(PhiCIdentifier::new("x"),8),
        PhiCInstruction::Mov(PhiCMemType::Stack,PhiCMemType::Slot(PhiCIdentifier::new("x"))),
        PhiCInstruction::Return(PhiCMemType::Slot(PhiCIdentifier::new("x"))),
    ];
    let segment = PhiCSegment::new(ins);
    vm.define_function(&mut module,PhiCIdentifier::new("A"),&[],&[PhiCType::Int64],segment);
    module.finalize_definitions().unwrap();
    let func = module.get_finalized_function(vm.function_ids.get(&PhiCIdentifier::new("A")).unwrap().clone());
    let transmute : fn() -> i32 = unsafe{transmute(func)};
    println!("{}",transmute());
}