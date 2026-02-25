use std::mem::transmute;
use indexmap::IndexMap;
use phic_ir::{vm::{ir::phic_identifier::PhiCIdentifier, phic_instruction::PhiCInstruction, phic_segment::PhiCSegment, phic_vm::{PhiCVM, initialize_phi_module}}};
use phic_ir::types::phic_type_decl::PhiCTypeDecl;

pub fn main() {
    let mut module = initialize_phi_module();
    let mut vm = PhiCVM::new();
    let segment = PhiCSegment::new(vec![
        PhiCInstruction::Alloc(PhiCIdentifier::new("abx"),PhiCTypeDecl::Int32,1),
        PhiCInstruction::Var(PhiCIdentifier::new("ptr"),PhiCIdentifier::new("abx")),
        PhiCInstruction::PushInt32(PhiCIdentifier::new("abx"),10),
        PhiCInstruction::Get(PhiCIdentifier::new("ptr"),PhiCIdentifier::new("abx")),
        PhiCInstruction::Store(PhiCIdentifier::new("abx")),
        PhiCInstruction::Get(PhiCIdentifier::new("ptr"),PhiCIdentifier::new("abx")),
        PhiCInstruction::Load(PhiCIdentifier::new("abx")),
        PhiCInstruction::Get(PhiCIdentifier::new("ptr"),PhiCIdentifier::new("abx")),
        PhiCInstruction::Free(PhiCIdentifier::new("abx")),
        PhiCInstruction::Return(PhiCIdentifier::new("abx"))
    ]);
    vm.declare_function(&mut module,PhiCIdentifier::new("A"),IndexMap::new(),vec![PhiCTypeDecl::Int32],segment);
    module.finalize_definitions().unwrap();
    let func = module.get_finalized_function(vm.function_ids.get(&PhiCIdentifier::new("A")).unwrap().clone());
    let transmute : fn() -> i32 = unsafe{transmute(func)};
    println!("{}",transmute());
}