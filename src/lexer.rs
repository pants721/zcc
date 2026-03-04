
#[derive(Debug, PartialEq)]
pub enum Token {
    Literal(u64),
    Identifier(String),
    Keyword(Keyword),
    Operator(Operator),
}

#[derive(Debug, PartialEq)]
pub enum Keyword {

}

#[derive(Debug, PartialEq)]
pub enum Operator {
    Plus,
    Minus,
    Divide,
    Multiply,
}
