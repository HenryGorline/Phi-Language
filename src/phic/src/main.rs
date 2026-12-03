use phic::core::phic_compiler::PhiCCompiler;
use phic::core::phic_runtime::register_jit;
use crate::grammar::phic_parser::PhiCParser;

pub mod mem;
pub mod grammar;
pub fn main() {
    let input = std::fs::read_to_string("Main.phi").unwrap();
    let mut parser = PhiCParser::new(&input);
    let mut compiler = PhiCCompiler::new();
    let root = parser.parse_module().unwrap();
    let output = compiler.compile(root).unwrap();
    let func = output.get_entry_point();
    let transmute: fn() -> i32 = unsafe { std::mem::transmute(func) };
    println!("{}", transmute());

}