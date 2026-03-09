#[derive(Debug, Clone, PartialEq)]
pub struct PhiCAssemblerToken {
    pub token_type: PhiCAssemblerTokenType,
    pub value: Option<String>,
}
#[derive(Debug, Clone, PartialEq)]
pub enum PhiCAssemblerTokenType {
    OpenBrace,
    CloseBrace,
    Semicolon,
    Dot,
    Comma,
    Hex,
    
    Identifier,

    Bool,
    Char,
    Float32,
    Float64,
    Int8,
    Int16,
    Int32,
    Int64,

    Fn,
    Push,
    Var,
    Get,
    Set,
}
impl PhiCAssemblerToken {
    pub fn new(token_type: PhiCAssemblerTokenType, value: Option<String>) -> PhiCAssemblerToken {
        PhiCAssemblerToken { token_type, value }
    }
    pub fn empty(token_type: PhiCAssemblerTokenType) -> PhiCAssemblerToken {
        PhiCAssemblerToken {
            token_type,
            value: None,
        }
    }
}
