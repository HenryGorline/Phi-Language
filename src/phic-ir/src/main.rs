use indexmap::IndexMap;
use phic_ir::vm::{
    phic_instruction::PhiCInstruction,
    phic_segment::PhiCSegment,
    phic_module::{PhiCVM, initialize_phi_module},
    types::phic_type::PhiCIRType,
};
use std::mem::transmute;

pub fn main() {
    let mut module = initialize_phi_module();
    let mut vm = PhiCVM::new();
    let segment = PhiCSegment::new(vec![
        PhiCInstruction::NextScope,
        PhiCInstruction::Var(Some(PhiCIRType::Int32),"value"),
        PhiCInstruction::GetRef("value"),
        PhiCInstruction::NextScope,
        PhiCInstruction::Var(None,"ptr"),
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
