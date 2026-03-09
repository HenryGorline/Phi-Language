use crate::{assembly::grammar::{phic_assembler_lexer::PhiCAssemblerLexer, phic_assembler_token::{PhiCAssemblerToken, PhiCAssemblerTokenType}}, vm::phic_instruction::{PhiCInstruction, PhiCPushOperands}};
#[derive(Clone, Debug, PartialEq)]
pub enum PhiCAssemblyParseError {
    UnexpectedToken(String),
}
#[derive(Clone, Debug, PartialEq)]
pub struct PhiCAssemblyParser {
    pub tokens: Vec<PhiCAssemblerToken>,
    pub position: usize,
}
impl PhiCAssemblyParser {
    pub fn new(name: String) -> PhiCAssemblyParser {
        let mut lexer = PhiCAssemblerLexer::new(name);
        PhiCAssemblyParser {
            tokens: lexer.tokenize(),
            position: 0,
        }
    }
    pub fn consume(&mut self, expected_type: PhiCAssemblerTokenType) -> Result<PhiCAssemblerToken, PhiCAssemblyParseError> {
        if self.position >= self.tokens.len() {
            return Err(PhiCAssemblyParseError::UnexpectedToken(format!(
                "Expected {:?} but reached end of input",
                expected_type
            )));
        }

        let current_token = &self.tokens[self.position];
        if current_token.token_type == expected_type {
            let token = current_token.clone();
            self.position += 1;
            Ok(token)
        } else {
            Err(PhiCAssemblyParseError::UnexpectedToken(format!(
                "Expected {:?}, found {:?}",
                expected_type, current_token.token_type
            )))
        }
    }
    pub fn parse_push_instruction(&mut self) -> Result<PhiCInstruction, PhiCAssemblyParseError> {
        self.consume(PhiCAssemblerTokenType::Push)?;
        self.consume(PhiCAssemblerTokenType::Dot)?;
        let push = self.parse_push_operand()?;
        Ok(PhiCInstruction::Push(push))
    }
    pub fn parse_push_operand(&mut self) -> Result<PhiCPushOperands, PhiCAssemblyParseError> {
        let token = self.tokens[self.position].clone();
        match token.token_type {
            PhiCAssemblerTokenType::Bool => {
                self.consume(PhiCAssemblerTokenType::Bool);
                let hex = self.consume(PhiCAssemblerTokenType::Hex)?;
                let int = i64::from_str_radix(&hex.value.unwrap(), 16).unwrap();
                Ok(PhiCPushOperands::Bool(int != 0))
            }
            PhiCAssemblerTokenType::Char => {
                self.consume(PhiCAssemblerTokenType::Char);
                let hex = self.consume(PhiCAssemblerTokenType::Hex)?;
                let int = i64::from_str_radix(&hex.value.unwrap(), 16).unwrap();
                Ok(PhiCPushOperands::Char(int as u8 as char))
            }
            PhiCAssemblerTokenType::Float32 => {
                self.consume(PhiCAssemblerTokenType::Float32);
                let hex = self.consume(PhiCAssemblerTokenType::Hex)?;                
                let int = u32::from_str_radix(&hex.value.unwrap(), 16).unwrap();
                let float = f32::from_bits(int);
                Ok(PhiCPushOperands::Float32(float))
            }
            PhiCAssemblerTokenType::Float64 => {
                self.consume(PhiCAssemblerTokenType::Float64);
                let hex = self.consume(PhiCAssemblerTokenType::Hex)?;                
                let int = u64::from_str_radix(&hex.value.unwrap(), 16).unwrap();
                let float = f64::from_bits(int);
                Ok(PhiCPushOperands::Float64(float))
            }
            PhiCAssemblerTokenType::Int8 => {
                self.consume(PhiCAssemblerTokenType::Int8);
                let hex = self.consume(PhiCAssemblerTokenType::Hex)?;                
                let int = i64::from_str_radix(&hex.value.unwrap(), 16).unwrap();
                Ok(PhiCPushOperands::Int8(int as i8))
            }
            PhiCAssemblerTokenType::Int16 => {
                self.consume(PhiCAssemblerTokenType::Int16);
                let hex = self.consume(PhiCAssemblerTokenType::Hex)?;                
                let int = i64::from_str_radix(&hex.value.unwrap(), 16).unwrap();
                Ok(PhiCPushOperands::Int16(int as i16))
            }
            PhiCAssemblerTokenType::Int32 => {
                self.consume(PhiCAssemblerTokenType::Int32);
                let hex = self.consume(PhiCAssemblerTokenType::Hex)?;                
                let int = i64::from_str_radix(&hex.value.unwrap(), 16).unwrap();
                Ok(PhiCPushOperands::Int32(int as i32))
            }
            PhiCAssemblerTokenType::Int64 => {
                self.consume(PhiCAssemblerTokenType::Int64);
                let hex = self.consume(PhiCAssemblerTokenType::Hex)?;                
                let int = i64::from_str_radix(&hex.value.unwrap(), 16).unwrap();
                Ok(PhiCPushOperands::Int64(int))
            }
            _ => Err(PhiCAssemblyParseError::UnexpectedToken(format!(
                "Expected push operand, found {:?}",
                token.token_type
            ))),
        }
    }
}
