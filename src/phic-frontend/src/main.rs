use phic_frontend::compiler::phic_compiler::PhiCCompiler;
use phic_frontend::grammar::phic_parser::PhiCParser;
use phic_ir::vm::phic_module::initialize_phi_module;

pub fn main() {
    let input = std::fs::read_to_string("Main.phi").unwrap();
    let mut parser = PhiCParser::new(&input);
    let mut module = initialize_phi_module();
    let mut compiler = PhiCCompiler::new();
    compiler.declare_module(&mut module, parser.parse_module().unwrap());
    module.finalize_definitions().unwrap();
    let finalized = module.get_finalized_function(*compiler.modules[0].function_ids.get("Main").unwrap());
    let transmute : fn() -> i32 = unsafe{std::mem::transmute(finalized)};
    println!("{}",transmute());


}
