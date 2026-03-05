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

    Assign,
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
        match self.current {
            Some(c) if c.is_alphabetic() || c == '_' => Ok(self.lex_ident_or_keyword()),
            Some(c) if c.is_numeric() => self.lex_number(),
            _ => self.lex_op_or_punct(),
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

    fn lex_ident_or_keyword(&mut self) -> LexResult<Token> {
        let start_pos = self.position.clone();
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
            return Err(LexError::InvalidIdentifier {
                found_char: self.current,
                line: start_pos.line,
                column: start_pos.column,
            });
        }

        match buffer.as_str() {
            "int" => Ok(Token::Keyword(Keyword::Int)),
            "return" => Ok(Token::Keyword(Keyword::Return)),
            "if" => Ok(Token::Keyword(Keyword::If)),
            _ => Ok(Token::Ident(buffer)),
        }
    }

    fn lex_number(&mut self) -> LexResult<Token> {
        let start_pos = self.position.clone();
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

        if let Some(next) = self.peek() && next.is_alphabetic() {
            // TODO: THROW SOME ERROR
        }

        self.bump();

        let mut num: u64 = 0;
        while (!buffer.is_empty()) {
            let val = u64::from(buffer.pop_front().unwrap());
            num += val * 10u64.pow((buffer.len() - 1) as u32);
        }

        Ok(Token::IntLiteral(num))
    }

    fn lex_op_or_punct(&mut self) -> LexResult<Token> {
        let start_pos = self.position.clone();

        loop {
            match self.current {
                Some(c) if (c == '=' || c == '!' || c == '+')
                    && (self.peek() == Some('=')) => {

                }
            }
        }
    }
}
