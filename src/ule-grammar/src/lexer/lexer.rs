use std::collections::HashMap;

use crate::{token::Token};
use crate::lexer::pattern::Pattern;

#[derive(Debug,Clone)]
pub struct Lexer{
    pub keywords: HashMap<String,String>,
    pub patterns: Vec<Pattern>
}
impl Lexer {
    pub fn new(keywords: HashMap<String,String>,patterns: Vec<Pattern>)->Lexer{
        Lexer{
            keywords,
            patterns
        }
    }
    pub fn lex(&self,text: String)->Vec<Token>{
        let mut tokens: Vec<Token> = Vec::new();
        let mut index = 0;
        while index < text.len() {
            let c = text.chars().nth(index).unwrap();
            if c.is_whitespace(){
                index += 1;
                continue;
            }
            for keyword in self.keywords.keys() {
                if index + keyword.len() <= text.len() && *keyword == text[index..index + keyword.len()].to_string() {
                    tokens.push(Token::new(keyword.to_string(), text[index..index + keyword.len()].to_string()));
                    index += keyword.len();
                    continue;
                }
            }
            for pattern in self.patterns.iter() {
                if index < text.len() && (pattern.start)(text.chars().nth(index).unwrap()) {
                    let mut value = String::new();
                    while index < text.len() {
                        let current_char = text.chars().nth(index).unwrap();
                        if !(pattern.next)(current_char) {
                            break;
                        }
                        value.push(current_char);
                        index += 1;
                    }
                    tokens.push((pattern.token)(value));
                }
            }
        }
        tokens
    }
}