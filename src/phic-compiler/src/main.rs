use std::mem::transmute;

use phic_compiler::{ast::phic_block::PhiCBlock, grammar::phic_parser::PhiCParser};
use phic_ir::{indexmap::IndexMap, vm::{phic_vm::{PhiCVM, initialize_phi_module}, types::{phic_type::PhiCIRType, phic_value::PhiCIRValue}}};

pub fn main() {
    let input = std::fs::read_to_string("Test.phi").unwrap();
    let mut parser = PhiCParser::new(&input);
    let mut jit = initialize_phi_module();
    let mut vm = PhiCVM::new();
    let module = parser.parse_module().unwrap();
    module.compile(&mut jit, &mut vm).unwrap();
    jit.finalize_definitions().unwrap();
    let func = jit.get_finalized_function(vm.peek_module().unwrap().function_ids.get("Main").unwrap().clone());
    let transmute: fn() -> i32 = unsafe { transmute(func) };
    println!("{}", transmute());


}
