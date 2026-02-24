use std::mem::transmute;
use indexmap::IndexMap;
use phic_ir::{vm::{ir::phic_identifier::PhiCIdentifier, phic_instruction::PhiCInstruction, phic_segment::PhiCSegment, phic_vm::{PhiCVM, initialize_phi_module}}};
use phic_ir::types::phic_type_decl::PhiCTypeDecl;

pub fn main() {
    let mut module = initialize_phi_module();
    let mut vm = PhiCVM::new();
    let segment = PhiCSegment::new(vec![
        PhiCInstruction::Get(PhiCIdentifier::new("x"),PhiCIdentifier::new("abx")),
        PhiCInstruction::Return(PhiCIdentifier::new("abx"))
    ]);
    vm.declare_function(&mut module,PhiCIdentifier::new("A"),IndexMap::from([(PhiCIdentifier::new("x"),PhiCTypeDecl::Int32)]),vec![PhiCTypeDecl::Int32],segment);
    vm.declare_function(&mut module,PhiCIdentifier::new("B"),IndexMap::new(),vec![PhiCTypeDecl::Int32],PhiCSegment::new(vec![
        PhiCInstruction::PushInt32(PhiCIdentifier::new("abx"),10),
        PhiCInstruction::Call(PhiCIdentifier::new("A"),PhiCIdentifier::new("abx")),
        PhiCInstruction::Return(PhiCIdentifier::new("abx")),
    ]));
    module.finalize_definitions().unwrap();
    let func = module.get_finalized_function(vm.function_ids.get(&PhiCIdentifier::new("B")).unwrap().clone());
    let transmute : fn() -> i32 = unsafe{transmute(func)};
    println!("{}",transmute());
}