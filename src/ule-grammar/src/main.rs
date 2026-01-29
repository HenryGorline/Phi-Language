use std::collections::HashMap;
use ule_grammar::lexer::lexer::Lexer;
use ule_grammar::lexer::pattern::identifier;
use ule_grammar::parser::parser::Parser;

pub fn main() {
    // Create lexer with "int" keyword and identifier pattern
    let mut keywords = HashMap::new();
    keywords.insert("int".to_string(), "int".to_string());
    
    let patterns = vec![identifier()];
    
    let lexer = Lexer::new(keywords, patterns);
    
    let mut rules = HashMap::new();
    
    let int_declaration = Parser::sequence(vec![
        Parser::literal("int".to_string()),
        Parser::literal("Identifier".to_string()),
    ]);
    
    rules.insert("int_declaration".to_string(), int_declaration);
    
    let parser = Parser::new(rules, "int_declaration".to_string());
    
    // Test cases
    let test_cases = vec![
        "int x",
        "int myVariable",
    ];
    
    for test_case in test_cases {
        println!("Input: {}", test_case);
        
        // Lex the input
        let tokens = lexer.lex(test_case.to_string());
        println!("Tokens: {:?}", tokens);
        
        // Parse the tokens
        match parser.parse(tokens) {
            Ok(parsed_tokens) => {
                println!("Parse successful: {:?}", parsed_tokens);
            }
            Err(error) => {
                println!("Parse error: {}", error);
            }
        }
        println!();
    }
}
