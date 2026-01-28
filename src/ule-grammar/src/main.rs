use std::collections::HashMap;

use ule_grammar::{lexer::Lexer, pattern::{Pattern, identifier}};

pub fn main(){
    let lexer = Lexer::new(HashMap::from([(
        String::from("int"),
        String::from("Int")
    )]),vec![
        identifier()
    ]);
    println!("{:?}",lexer.lex(String::from("int X int y int qth")));
}