use phic_frontend::grammar::phic_parser::PhiCParser;

fn main() {
    let code = "module Test;

fun Add(span : [&]char) : char {
    return span[0];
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
