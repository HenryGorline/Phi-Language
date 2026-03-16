use phic_compiler::grammar::phic_parser::PhiCParser;

fn main() {
    let test_code = r#"
module String;

class Holder(private int64 x){
    public var Left : int64 {
        get {
            return this.x;
        }
        set {
            this.x = value;
        }
    }

}
fun Main() int64 {
    return 0;
}
"#;

    let mut parser = PhiCParser::new(test_code.to_string());
    match parser.parse_module() {
        Ok(_) => println!("Parsing successful!"),
        Err(e) => println!("Parsing failed: {:?}", e),
    }
}
