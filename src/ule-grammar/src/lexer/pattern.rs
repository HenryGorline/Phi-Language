use crate::token::Token;

#[derive(Debug,Clone)]
pub struct Pattern{
    pub start: fn(char) -> bool,
    pub next: fn(char) -> bool,
    pub token: fn(String) -> Token
}
impl Pattern{
    pub fn new(start: fn(char) -> bool, next: fn(char) -> bool, token: fn(String) -> Token)->Pattern{
        Pattern{start, next, token}
    }
}
pub fn identifier() -> Pattern{
    Pattern::new(|c|c.is_ascii_alphabetic(),|c|c.is_ascii_alphanumeric() || c == '_',|s|Token::new(String::from("Identifier"),s))
}