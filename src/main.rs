use crate::lexer::Lexer;

mod lexer;

fn main() {
    let src_bytes = include_str!("../ex.c");
    
    let mut lexer = Lexer::new(src_bytes);
    for tok in lexer.tokens() {
        println!("{:?}", tok);
    }
}
