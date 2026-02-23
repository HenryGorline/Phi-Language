use std::mem::transmute;
use phic_ir::{types::phic_type_def::PhiCTypeDef, vm::{ir::phic_identifier::PhiCIdentifier, phic_instruction::PhiCInstruction, phic_segment::PhiCSegment, phic_vm::{PhiCVM, initialize_phi_module}}};

pub fn main() {
    let mut module = initialize_phi_module();
    let mut vm = PhiCVM::new();
    let ins = &[

    ];
    let segment = PhiCSegment::new(ins);
    vm.declare_function(&mut module,PhiCIdentifier::new("A"),vec![],vec![PhiCTypeDef::Ptr(Box::new(PhiCTypeDef::Char))],segment);
    module.finalize_definitions().unwrap();
    let func = module.get_finalized_function(vm.function_ids.get(&PhiCIdentifier::new("A")).unwrap().clone());
    let transmute : fn() -> i32 = unsafe{transmute(func)};
    println!("{}",transmute());
}