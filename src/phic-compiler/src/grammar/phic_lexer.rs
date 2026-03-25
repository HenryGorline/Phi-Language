use crate::grammar::phic_token::{PhiCToken, PhiCTokenType};

#[derive(Clone, Debug, PartialEq)]
pub struct PhiCLexer {
    input: String,
    position: usize,
}
impl PhiCLexer {
    pub fn new(input: String) -> Self {
        Self { input, position: 0 }
    }
    pub fn tokenize(&mut self) -> Vec<PhiCToken> {
        let mut tokens = Vec::new();
        while self.position < self.input.len() {
            let char = self.current_char();
            if char.is_whitespace() {
                self.next();
                continue;
            }
            if char.is_alphabetic() || char == '_' {
                tokens.push(self.scan_keyword());
            } else if char == '0' && self.peek_char() == 'b' {
                tokens.push(self.scan_binary());
            } else if char.is_digit(10) {
                tokens.push(self.scan_number());
            } else if char == '\'' {
                tokens.push(self.scan_char());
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
    pub fn scan_keyword(&mut self) -> PhiCToken {
        let start = self.position;
        while self.position < self.input.len()
            && (self.current_char().is_alphanumeric() || self.current_char() == '_')
        {
            self.next();
        }
        let value = &self.input[start..self.position];
        match value {
            "void" => PhiCToken::new(PhiCTokenType::Void, None),
            "unknown" => PhiCToken::new(PhiCTokenType::Unknown, None),

            "bool" => PhiCToken::new(PhiCTokenType::Bool, None),
            "char" => PhiCToken::new(PhiCTokenType::Char, None),
            "float32" => PhiCToken::new(PhiCTokenType::Float32, None),
            "float64" => PhiCToken::new(PhiCTokenType::Float64, None),
            "int8" => PhiCToken::new(PhiCTokenType::Int8, None),
            "int16" => PhiCToken::new(PhiCTokenType::Int16, None),
            "int32" => PhiCToken::new(PhiCTokenType::Int32, None),
            "int64" => PhiCToken::new(PhiCTokenType::Int64, None),
            "bit8" => PhiCToken::new(PhiCTokenType::Bit8, None),
            "bit16" => PhiCToken::new(PhiCTokenType::Bit16, None),
            "bit32" => PhiCToken::new(PhiCTokenType::Bit32, None),
            "bit64" => PhiCToken::new(PhiCTokenType::Bit64, None),
            "true" => PhiCToken::new(PhiCTokenType::BoolLiteral, Some(String::from("true"))),
            "false" => PhiCToken::new(PhiCTokenType::BoolLiteral, Some(String::from("false"))),
            "module" => PhiCToken::new(PhiCTokenType::Module, None),
            "fun" => PhiCToken::new(PhiCTokenType::Fun, None),
            "var" => PhiCToken::new(PhiCTokenType::Var, None),
            "val" => PhiCToken::new(PhiCTokenType::Val, None),
            "return" => PhiCToken::new(PhiCTokenType::Return, None),
            "if" => PhiCToken::new(PhiCTokenType::If, None),
            "else" => PhiCToken::new(PhiCTokenType::Else, None),
            "assert" => PhiCToken::new(PhiCTokenType::Assert, None),
            "switch" => PhiCToken::new(PhiCTokenType::Switch, None),
            "case" => PhiCToken::new(PhiCTokenType::Case, None),
            "is" => PhiCToken::new(PhiCTokenType::Is, None),
            "for" => PhiCToken::new(PhiCTokenType::For, None),
            "as" => PhiCToken::new(PhiCTokenType::As, None),
            "new" => PhiCToken::new(PhiCTokenType::New, None),
            "ref" => PhiCToken::new(PhiCTokenType::Ref, None),
            "class" => PhiCToken::new(PhiCTokenType::Class, None),
            "interf" => PhiCToken::new(PhiCTokenType::Interface, None),
            "get" => PhiCToken::new(PhiCTokenType::Get, None),
            "set" => PhiCToken::new(PhiCTokenType::Set, None),
            "some" => PhiCToken::new(PhiCTokenType::Identifier, Some(String::from("some"))),
            "none" => PhiCToken::new(PhiCTokenType::Identifier, Some(String::from("none"))),
            _ => PhiCToken::new(PhiCTokenType::Identifier, Some(String::from(value))),
        }
    }
    pub fn scan_char(&mut self) -> PhiCToken {
        let start = self.position;
        if self.current_char() != '\'' {
            self.next();
            return PhiCToken::empty(PhiCTokenType::Identifier);
        }
        self.next();
        if self.position >= self.input.len() {
            return PhiCToken::empty(PhiCTokenType::Identifier);
        }
        let char_content = self.current_char();
        self.next();
        
        // Handle escape sequences
        if char_content == '\\' {
            if self.position >= self.input.len() {
                return PhiCToken::empty(PhiCTokenType::Identifier);
            }
            self.next();
            if self.position >= self.input.len() || self.current_char() != '\'' {
                return PhiCToken::empty(PhiCTokenType::Identifier);
            }
            self.next();
            let value = &self.input[start..self.position];
            PhiCToken::new(PhiCTokenType::CharLiteral, Some(String::from(value)))
        } else {
            if self.position >= self.input.len() || self.current_char() != '\'' {
                return PhiCToken::empty(PhiCTokenType::Identifier);
            }
            self.next();
            let value = &self.input[start..self.position];
            PhiCToken::new(PhiCTokenType::CharLiteral, Some(String::from(value)))
        }
    }
    pub fn scan_number(&mut self) -> PhiCToken {
        let start = self.position;
        let mut has_dot = false;
        while self.position < self.input.len()
            && (self.current_char().is_digit(10) || self.current_char() == '.')
        {
            if self.current_char() == '.' {
                has_dot = true;
            }
            self.next();
        }
        let value = &self.input[start..self.position];
        if has_dot {
            PhiCToken::new(PhiCTokenType::FloatLiteral, Some(String::from(value)))
        } else {
            PhiCToken::new(PhiCTokenType::IntLiteral, Some(String::from(value)))
        }
    }
    pub fn scan_binary(&mut self) -> PhiCToken {
        let start = self.position;
        self.next();
        self.next();
        while self.position < self.input.len() && (self.current_char() == '0' || self.current_char() == '1') {
            self.next();
        }
        
        let value = &self.input[start..self.position];
        PhiCToken::new(PhiCTokenType::BitLiteral, Some(String::from(value)))
    }
    pub fn scan_operator(&mut self) -> PhiCToken {
        let char = self.current_char();
        match char {
            '(' => {
                self.next();
                PhiCToken::new(PhiCTokenType::OpenParen, None)
            }
            ')' => {
                self.next();
                PhiCToken::new(PhiCTokenType::CloseParen, None)
            }
            '{' => {
                self.next();
                PhiCToken::new(PhiCTokenType::OpenBrace, None)
            }
            '}' => {
                self.next();
                PhiCToken::new(PhiCTokenType::CloseBrace, None)
            }
            '[' => {
                self.next();
                PhiCToken::new(PhiCTokenType::OpenSquare, None)
            }
            ']' => {
                self.next();
                PhiCToken::new(PhiCTokenType::CloseSquare, None)
            }
            ',' => {
                self.next();
                PhiCToken::new(PhiCTokenType::Comma, None)
            }
            '.' => {
                self.next();
                let next = self.current_char();
                if next == '.' {
                    self.next();
                    let next_next = self.current_char();
                    if next_next == '.' {
                        self.next();
                        PhiCToken::new(PhiCTokenType::Ellipsis, None)
                    } else {
                        PhiCToken::new(PhiCTokenType::Dot, None)
                    }
                } else {
                    PhiCToken::new(PhiCTokenType::Dot, None)
                }
            }
            ';' => {
                self.next();
                PhiCToken::new(PhiCTokenType::Semicolon, None)
            }
            ':' => {
                self.next();
                PhiCToken::new(PhiCTokenType::Colon, None)
            }
            '=' => {
                self.next();
                let char = self.current_char();
                if char == '=' {
                    self.next();
                    PhiCToken::new(PhiCTokenType::Eq, None)
                } else {
                    PhiCToken::empty(PhiCTokenType::Assign)
                }
            }
            '?' => {
                self.next();
                PhiCToken::new(PhiCTokenType::Question, None)
            }
            '+' => {
                self.next();
                PhiCToken::new(PhiCTokenType::Add, None)
            }
            '-' => {
                self.next();
                PhiCToken::new(PhiCTokenType::Sub, None)
            }
            '*' => {
                self.next();
                PhiCToken::new(PhiCTokenType::Mul, None)
            }
            '/' => {
                self.next();
                PhiCToken::new(PhiCTokenType::Div, None)
            }
            '%' => {
                self.next();
                PhiCToken::new(PhiCTokenType::Rem, None)
            }
            '>' => {
                self.next();
                let char = self.current_char();
                if char == '=' {
                    self.next();
                    PhiCToken::new(PhiCTokenType::Gte, None)
                }
                else if char == '>' {
                    self.next();
                    PhiCToken::new(PhiCTokenType::Shr, None)
                }
                else {
                    PhiCToken::new(PhiCTokenType::Gt, None)
                }
            }
            '<' => {
                self.next();
                let char = self.current_char();
                if char == '=' {
                    self.next();
                    PhiCToken::new(PhiCTokenType::Lte, None)
                } 
                else if char == '<' {
                    self.next();
                    PhiCToken::new(PhiCTokenType::Shl, None)
                }
                else {
                    PhiCToken::new(PhiCTokenType::Lt, None)
                }
            }
            '!' => {
                self.next();
                let char = self.current_char();
                if char == '=' {
                    self.next();
                    PhiCToken::new(PhiCTokenType::Neq, None)
                } else {
                    PhiCToken::new(PhiCTokenType::Not, None)
                }
            }
            '&' => {
                self.next();
                PhiCToken::new(PhiCTokenType::And, None)
            }
            '|' => {
                self.next();
                PhiCToken::new(PhiCTokenType::Or, None)
            }
            '^' => {
                self.next();
                PhiCToken::new(PhiCTokenType::Xor, None)
            }
            _ => {
                self.next();
                PhiCToken::empty(PhiCTokenType::Identifier)
            }
        }
    }
}
