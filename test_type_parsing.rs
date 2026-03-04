use phic_frontend::grammar::phic_parser::PhiCParser;

fn main() {
    // Test just the type parsing part
    let code = "[&]char";
    
    let mut parser = PhiCParser::new(code);
    match parser.parse_type() {
        Ok(ty) => {
            println!("Successfully parsed type: {:?}", ty);
        }
        Err(e) => {
            println!("Parse error: {:?}", e);
        }
    }
}
