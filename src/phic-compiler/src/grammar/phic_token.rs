#[derive(Clone,Debug,PartialEq)]
pub struct PhiCToken<'a>{
    pub token_type: PhiCTokenType,
    pub value: Option<&'a str>,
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
    Bool,
    Char,
    Float32,
    Float64,
    Int8,
    Int16,
    Int32,
    Int64,

    BoolLiteral,
    CharLiteral,
    FloatLiteral,
    IntLiteral,

    Module,
    Fun,
    Var,
    Val,
    Return,
    If,
    Else,
    For,

    New,
    Ref,
    Record,
    Class
}

impl<'a> PhiCToken<'a>{
    pub fn new(token_type: PhiCTokenType, value: Option<&'a str>) -> PhiCToken<'a> {
        PhiCToken { token_type, value }
    }
    pub fn empty(token_type: PhiCTokenType) -> PhiCToken<'a> {
        PhiCToken { token_type, value: None }
    }
}
