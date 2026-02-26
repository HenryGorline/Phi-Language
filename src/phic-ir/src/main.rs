use indexmap::IndexMap;
use phic_ir::vm::{
    phic_instruction::PhiCInstruction,
    phic_segment::PhiCSegment,
    phic_vm::{PhiCVM, initialize_phi_module},
    types::phic_type_decl::PhiCIRType,
};
use std::mem::transmute;

pub fn main() {
    let mut module = initialize_phi_module();
    let mut vm = PhiCVM::new();
    let segment = PhiCSegment::new(vec![
        PhiCInstruction::NextScope,
        PhiCInstruction::VarTyped(PhiCIRType::Int32, "value"),
        PhiCInstruction::Addr("value"),
        PhiCInstruction::NextScope,
        PhiCInstruction::Var("ptr"),
        PhiCInstruction::PushInt32(16),
        PhiCInstruction::Set("ptr"),
        PhiCInstruction::PrevScope,
        PhiCInstruction::PushInt32(10),
        PhiCInstruction::Return,
        PhiCInstruction::PrevScope,
    ]);
    vm.declare_function(
        &mut module,
        "A",
        IndexMap::new(),
        vec![PhiCIRType::Int32],
        segment,
    );
    module.finalize_definitions().unwrap();
    let func = module.get_finalized_function(vm.function_ids.get("A").unwrap().clone());
    let transmute: fn() -> i32 = unsafe { transmute(func) };
    println!("{}", transmute());
}
