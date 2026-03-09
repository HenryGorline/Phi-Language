use crate::assembly::grammar::phic_assembler_token::{PhiCAssemblerToken, PhiCAssemblerTokenType};

#[derive(Clone, Debug, PartialEq)]
pub struct PhiCAssemblerLexer {
    input: String,
    position: usize,
}
impl PhiCAssemblerLexer {
    pub fn new(input: String) -> Self {
        Self { input, position: 0 }
    }
    pub fn tokenize(&mut self) -> Vec<PhiCAssemblerToken> {
        let mut tokens = Vec::new();
        while self.position < self.input.len() {
            let char = self.current_char();
            if char.is_whitespace() {
                self.next();
                continue;
            }
            if char.is_alphabetic() || char == '_' {
                tokens.push(self.scan_keyword());
            } else if char == '0' && self.peek_char() == 'x' {
                tokens.push(self.scan_number());
            } else {
                tokens.push(self.scan_operator());
            }
        }
        tokens
    }
    pub fn current_char(&self) -> char {
        self.input.chars().nth(self.position).unwrap()
    }
    pub fn peek_char(&self) -> char {
        if self.position + 1 < self.input.len() {
            self.input[self.position + 1..].chars().next().unwrap()
        } else {
            '\0'
        }
    }
    pub fn next(&mut self) {
        if self.position < self.input.len() {
            self.position += 1;
        }
    }
    pub fn scan_keyword(&mut self) -> PhiCAssemblerToken {
        let start = self.position;
        while self.position < self.input.len()
            && (self.current_char().is_alphanumeric() || self.current_char() == '_')
        {
            self.next();
        }
        let value = &self.input[start..self.position];
        match value {
            "push" => PhiCAssemblerToken::new(PhiCAssemblerTokenType::Push, None),
            "bool" => PhiCAssemblerToken::new(PhiCAssemblerTokenType::Bool, None),
            "char" => PhiCAssemblerToken::new(PhiCAssemblerTokenType::Char, None),
            "f32" => PhiCAssemblerToken::new(PhiCAssemblerTokenType::Float32, None),
            "f64" => PhiCAssemblerToken::new(PhiCAssemblerTokenType::Float64, None),
            "i8" => PhiCAssemblerToken::new(PhiCAssemblerTokenType::Int8, None),
            "i16" => PhiCAssemblerToken::new(PhiCAssemblerTokenType::Int16, None),
            "i32" => PhiCAssemblerToken::new(PhiCAssemblerTokenType::Int32, None),
            "i64" => PhiCAssemblerToken::new(PhiCAssemblerTokenType::Int64, None),
            _ => PhiCAssemblerToken::new(PhiCAssemblerTokenType::Identifier, Some(String::from(value))),
        }
    }
    pub fn scan_number(&mut self) -> PhiCAssemblerToken {
        let start = self.position;
        
        if self.current_char() == '0' && self.peek_char() == 'x' {
            self.next();
            self.next();
            
            let hex_start = self.position;
            while self.position < self.input.len() && self.current_char().is_digit(16) {
                self.next();
            }
            
            if self.position > hex_start {
                let value = &self.input[hex_start..self.position];
                PhiCAssemblerToken::new(PhiCAssemblerTokenType::Hex, Some(String::from(value)))
            } 
            else {
                PhiCAssemblerToken::new(PhiCAssemblerTokenType::Identifier, Some(String::from(&self.input[start..self.position])))
            }
        } else {
            self.scan_keyword()
        }
    }
    pub fn scan_operator(&mut self) -> PhiCAssemblerToken {
        let char = self.current_char();
        match char {
            '{' => {
                self.next();
                PhiCAssemblerToken::new(PhiCAssemblerTokenType::OpenBrace, None)
            }
            '}' => {
                self.next();
                PhiCAssemblerToken::new(PhiCAssemblerTokenType::CloseBrace, None)
            }
            ',' => {
                self.next();
                PhiCAssemblerToken::new(PhiCAssemblerTokenType::Comma, None)
            }
            '.' => {
                self.next();
                PhiCAssemblerToken::new(PhiCAssemblerTokenType::Dot, None)
            }
            ';' => {
                self.next();
                PhiCAssemblerToken::new(PhiCAssemblerTokenType::Semicolon, None)
            }
            _ =>{
                self.next();
                PhiCAssemblerToken::empty(PhiCAssemblerTokenType::Identifier)
            }
        }
    }
}
