#[derive(Debug,Clone)]
pub struct Token{
    pub token_type:String,
    pub value:Option<String>
}
impl Token{
    pub fn new(token_type:String,value:String)->Token{
        Token{
            token_type,
            value:Some(value)
        }
    }
    pub fn empty(token_type:String)->Token{
        Token{
            token_type,
            value:None
        }
    }
}