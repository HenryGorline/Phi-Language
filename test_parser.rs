use phic_frontend::grammar::phic_parser::PhiCParser;

fn main() {
    let code = "module Test;

fun Main() : int64 {
    var x := &int64;
    return 0;
}";
    
    let mut parser = PhiCParser::new(code);
    match parser.parse_module() {
        Ok(module) => {
            println!("Successfully parsed!");
            println!("Module: {:?}", module);
        }
        Err(e) => {
            println!("Parse error: {:?}", e);
        }
    }
}
