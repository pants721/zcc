use std::collections::VecDeque;

#[derive(Debug, PartialEq)]
pub enum Token {
    IntLiteral(u64),
    Ident(String),
    Keyword(Keyword),
    Operator(Operator),
    Punct(Punct),
    Eof,
}

#[derive(Debug, PartialEq)]
pub enum Keyword {
    Int,
    Return,
    If,
}

#[derive(Debug, PartialEq)]
pub enum Operator {
    Plus,
    Minus,
    Star,
    Slash,
    Percent,

    Not,

    Eq,
    EqEq,
    NotEq,
    Lt,
    Gt,
    LtEq,
    GtEq,

    And,
    Or,
    AndAnd,
    OrOr,
}

#[derive(Debug, PartialEq)]
pub enum Punct {
    LParen,
    RParen,
    LBrace,
    RBrace,
    Semicolon,
    Comma,
}

#[derive(Debug)]
pub enum LexError {
    InvalidChar {
        c: char,
        line: usize,
        column: usize,
    },
    InvalidNumber {
        text: String,
        line: usize,
        column: usize,
    },
    InvalidIdentifier {
        found_char: Option<char>,
        line: usize,
        column: usize,
    }
}

type LexResult<T> = Result<T, LexError>;

#[derive(Debug, Clone, Copy)]
pub struct Position {
    pub line: usize,
    pub column: usize,
}

impl Default for Position {
    fn default() -> Self {
        Self { line: 1, column: 1 }
    }
}

pub struct Lexer<'src> {
    src: &'src str,
    chars: std::str::Chars<'src>,
    current: Option<char>,
    position: Position,
    peeked: Option<char>,
}

impl<'src> Lexer<'src> {
    pub fn new(src: &'src str) -> Self {
        let mut chars = src.chars();
        let current = chars.next();
        Self {
            src,
            chars,
            current,
            position: Position::default(),
            peeked: None,
        }

    }

    pub fn tokens(&mut self) -> Vec<Token> {
        let mut tokens = Vec::new();
        loop {
            match self.next_token() {
                Ok(Token::Eof) | Err(_) => break,
                Ok(tok) => tokens.push(tok),
            }
        }

        tokens
    }

    // Move to next char and return it
    fn bump(&mut self) -> Option<char> {
        if let Some(c) = self.current {
            if c == '\n' {
                self.position.line += 1;
                self.position.column = 1;
            } else {
                self.position.column += 1;
            }
        }
        self.current = self.chars.next();
        self.peeked = None;
        self.current
    }

    fn peek(&mut self) -> Option<char> {
        if (self.peeked.is_none()) {
            self.peeked = self.chars.clone().next();
        }

        return self.peeked;
    }

    pub fn next_token(&mut self) -> LexResult<Token> {
        self.skip_whitespace_and_comments();

        if let Some(tok) = self.lex_ident_or_keyword() {
            return Ok(tok);
        }

        if let Some(tok) = self.lex_number() {
            return Ok(tok);
        }

        if let Some(tok) = self.lex_op() {
            return Ok(tok);
        }

        if let Some(tok) = self.lex_punct() {
            return Ok(tok);
        }

        match self.current {
            Some(c) => Err(LexError::InvalidChar { c, line: self.position.line, column: self.position.column }),
            None => Ok(Token::Eof),
        }
    }

    fn skip_whitespace_and_comments(&mut self) {
        loop {
            match self.current {
                Some(c) if c.is_whitespace() => {
                    self.bump();
                },
                Some('/') => {
                    if self.peek() == Some('/') {
                        // Consume the //
                        self.bump();
                        self.bump();

                        while let Some(c) = self.current {
                            if c == '\n' {
                                break;
                            }
                            self.bump();
                        }
                    } else if self.peek() == Some('*') {
                        self.bump(); // take '/'
                        self.bump(); // take '*'
                        while let Some(c) = self.current {
                            if c == '*' && self.peek() == Some('/') {
                                self.bump();
                                self.bump();
                                break;
                            }
                            self.bump();
                        }
                    } else {
                        break;
                    }
                },
                _ => break,
            }
        }
    }

    fn lex_ident_or_keyword(&mut self) -> Option<Token> {
        let mut buffer = "".to_string();

        loop {
            match self.current {
                Some(c) if (!buffer.is_empty() && (c.is_alphanumeric() || c == '_')) // any character in the middle of ident
                || (buffer.is_empty() && (c.is_alphabetic() || c == '_')) => { // cant start with a number
                    buffer += &c.to_string();
                    self.bump();
                },
                _ => break,
            }
        }

        if buffer.is_empty() {
            return None;
        }

        match buffer.as_str() {
            "int" => Some(Token::Keyword(Keyword::Int)),
            "return" => Some(Token::Keyword(Keyword::Return)),
            "if" => Some(Token::Keyword(Keyword::If)),
            _ => Some(Token::Ident(buffer)),
        }
    }

    fn lex_number(&mut self) -> Option<Token> {
        let mut buffer = VecDeque::new();

        loop {
            match self.current {
                Some(c) if (c.is_numeric()) => {
                    buffer.push_back(c);
                    self.bump();
                },
                _ => break,
            }
        }

        if buffer.is_empty() {
            return None;
        }

        if let Some(next) = self.peek() && next.is_alphabetic() {
            // TODO: THROW SOME ERROR
        }

        self.bump();

        let mut num: u64 = 0;
        for c in buffer {
            let digit = c.to_digit(10).unwrap() as u64;
            num = num * 10 + digit;
        }

        Some(Token::IntLiteral(num))
    }

    fn lex_op(&mut self) -> Option<Token> {
        let op = match self.current {
            // ==, =
            Some('=') => {
                match self.peek() {
                    Some('=') => {
                        self.bump();
                        self.bump();
                        Some(Operator::EqEq)
                    },
                    _ => {
                        self.bump();
                        Some(Operator::Eq)
                    },
                }
            },
            // !=, !
            Some('!') => {
                match self.peek() {
                    Some('=') =>  {
                        self.bump();
                        self.bump();
                        Some(Operator::NotEq)
                    },
                    _ => {
                        self.bump();
                        Some(Operator::Not)
                    },
                }
            },
            // <=, <
            Some('<') => {
                match self.peek() {
                    Some('=') => {
                        self.bump();
                        self.bump();
                        Some(Operator::LtEq)
                    },
                    _ => {
                        self.bump();
                        Some(Operator::Lt)
                    },
                }
            },
            // >=, >
            Some('>') => {
                match self.peek() {
                    Some('=') => {
                        self.bump();
                        self.bump();
                        Some(Operator::GtEq)
                    },
                    _ => {
                        self.bump();
                        Some(Operator::Gt)
                    },
                }
            },
            // &&, &
            Some('&') => {
                match self.peek() {
                    Some('&') => {
                        self.bump();
                        self.bump();
                        Some(Operator::AndAnd)
                    },
                    _ => {
                        self.bump();
                        Some(Operator::And)
                    },
                }
            },
            // ||, |
            Some('|') => {
                match self.peek() {
                    Some('|') => {
                        self.bump();
                        self.bump();
                        Some(Operator::OrOr)
                    },
                    _ => {
                        self.bump();
                        Some(Operator::Or)
                    },
                }
            },
            Some('+') => {
                self.bump();
                Some(Operator::Plus)
            },
            Some('-') => {
                self.bump();
                Some(Operator::Minus)
            },
            Some('*') => {
                self.bump();
                Some(Operator::Star)
            },
            Some('/') => {
                self.bump();
                Some(Operator::Slash)
            },
            Some('%') => {
                self.bump();
                Some(Operator::Percent)
            },
            _ => None,
        };

        match op {
            Some(o) => Some(Token::Operator(o)),
            None => None,
        }
    }
    
    fn lex_punct(&mut self) -> Option<Token> {
        let punct = match self.current {
            Some('(') => {
                self.bump();
                Some(Punct::LParen)
            },
            Some(')') => {
                self.bump();
                Some(Punct::RParen)
            },
            Some('{') => {
                self.bump();
                Some(Punct::LBrace)
            },
            Some('}') => {
                self.bump();
                Some(Punct::RBrace)
            },
            Some(';') => {
                self.bump();
                Some(Punct::Semicolon)
            },
            Some(',') => {
                self.bump();
                Some(Punct::Comma)
            },
            _ => None,
        };

        match punct {
            Some(p) => Some(Token::Punct(p)),
            None => None,
        }
    }
}





#[cfg(test)]
mod tests {
    use super::*;

    fn lex_all(src: &str) -> Vec<Token> {
        let mut lexer = Lexer::new(src);

        lexer.tokens()
    }

    #[test]
    fn test_identifiers_and_keywords() {
        let src = "int foo return if bar _baz";
        let tokens = lex_all(src);

        assert_eq!(
            tokens,
            vec![
                Token::Keyword(Keyword::Int),
                Token::Ident("foo".into()),
                Token::Keyword(Keyword::Return),
                Token::Keyword(Keyword::If),
                Token::Ident("bar".into()),
                Token::Ident("_baz".into()),
            ]
        );
    }

    #[test]
    fn test_numbers() {
        let src = "0 123 9999";
        let tokens = lex_all(src);

        assert_eq!(
            tokens,
            vec![
                Token::IntLiteral(0),
                Token::IntLiteral(123),
                Token::IntLiteral(9999),
            ]
        );
    }

    #[test]
    fn test_operators() {
        let src = "+ - * / % = == != < <= > >= && & || | !";
        let tokens = lex_all(src);

        assert_eq!(
            tokens,
            vec![
                Token::Operator(Operator::Plus),
                Token::Operator(Operator::Minus),
                Token::Operator(Operator::Star),
                Token::Operator(Operator::Slash),
                Token::Operator(Operator::Percent),
                Token::Operator(Operator::Eq),
                Token::Operator(Operator::EqEq),
                Token::Operator(Operator::NotEq),
                Token::Operator(Operator::Lt),
                Token::Operator(Operator::LtEq),
                Token::Operator(Operator::Gt),
                Token::Operator(Operator::GtEq),
                Token::Operator(Operator::AndAnd),
                Token::Operator(Operator::And),
                Token::Operator(Operator::OrOr),
                Token::Operator(Operator::Or),
                Token::Operator(Operator::Not),
            ]
        );
    }

    #[test]
    fn test_punctuation() {
        let src = "( ) { } ; ,";
        let mut lexer = Lexer::new(src);

        let expected = vec![
            Token::Punct(Punct::LParen),
            Token::Punct(Punct::RParen),
            Token::Punct(Punct::LBrace),
            Token::Punct(Punct::RBrace),
            Token::Punct(Punct::Semicolon),
            Token::Punct(Punct::Comma),
        ];

        let mut tokens = Vec::new();
        for _ in 0..expected.len() {
            tokens.push(lexer.next_token().unwrap());
        }

        assert_eq!(tokens, expected);
    }

    #[test]
    fn test_skip_whitespace_and_comments() {
        let src = "   // comment\n  int /* multi\nline */ x";
        let tokens = lex_all(src);

        assert_eq!(
            tokens,
            vec![
                Token::Keyword(Keyword::Int),
                Token::Ident("x".into()),
            ]
        );
    }
}
