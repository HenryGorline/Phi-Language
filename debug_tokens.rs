use phic_frontend::grammar::phic_lexer::PhiCLexer;
use phic_frontend::grammar::phic_token::{PhiCToken, PhiCTokenType};

fn main() {
    let code = "[&]char";
    let mut lexer = PhiCLexer::new(code);
    let tokens = lexer.tokenize();
    
    println!("Tokens for '{}':", code);
    for (i, token) in tokens.iter().enumerate() {
        println!("  {}: {:?} = {:?}", i, token.token_type, token.value);
    }
}
