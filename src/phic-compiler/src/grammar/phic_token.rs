#[derive(Clone,Debug,PartialEq)]
pub struct PhiCToken{
    pub token_type: PhiCTokenType,
    pub value: Option<String>,
}
#[derive(Clone,Debug,PartialEq)]
pub enum PhiCTokenType{
    OpenParen,
    CloseParen,
    OpenBrace,
    CloseBrace,
    OpenSquare,
    CloseSquare,
    Comma,
    Dot,
    Semicolon,
    Colon,
    Assign,
    Question,
    Ellipsis,
    Identifier,

    Add,
    Sub,
    Mul,
    Div,
    Rem,
    Gt,
    Gte,
    Lt,
    Lte,
    Eq,
    Neq,
    And,
    Or,
    Xor,
    Shl,
    Shr,
    Not,

    Void,
    Unknown,
    Bool,
    Char,
    Float32,
    Float64,
    Int8,
    Int16,
    Int32,
    Int64,
    Bit8,
    Bit16,
    Bit32,
    Bit64,

    BoolLiteral,
    CharLiteral,
    FloatLiteral,
    IntLiteral,
    BitLiteral,

    Module,
    Fun,
    Var,
    Val,
    Return,
    If,
    Assert,
    Switch,
    Case,
    Is,
    Else,
    For,
    As,
    
    New,
    Ref,
    Class,
    Interface,
    Get,
    Set
}

impl PhiCToken{
    pub fn new(token_type: PhiCTokenType, value: Option<String>) -> PhiCToken {
        PhiCToken { token_type, value }
    }
    pub fn empty(token_type: PhiCTokenType) -> PhiCToken {
        PhiCToken { token_type, value: None }
    }
}
