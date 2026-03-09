use indexmap::IndexMap;
use phic_ir::{assembly::grammar::phic_assembler_parser::PhiCAssemblyParser, vm::{
    phic_instruction::PhiCInstruction,
    phic_segment::PhiCSegment,
    phic_vm::PhiCVM,
    types::phic_type::PhiCIRType,
}};
use std::mem::transmute;

pub fn main() {
    let string = "push.bool 0x80";
    let mut parser = PhiCAssemblyParser::new(string.to_string());
    println!("{:?}",parser.parse_push_instruction().unwrap());

}
