//! Grammar-driven JCL lexer (implements JCL.g4 token rules without regex parsing).

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenKind {
    SlashSlash,
    Comment,
    Operation,
    Name,
    Equals,
    Comma,
    LParen,
    RParen,
    Dot,
    Ampersand,
    Quoted,
    TempDsn,
    DatasetRef,
    Star,
    Dummy,
    Number,
    DataLine,
    InstreamEnd,
    Eof,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    pub kind: TokenKind,
    pub text: String,
    pub pos: usize,
}

const OPERATIONS: &[&str] = &[
    "JOB", "EXEC", "DD", "PROC", "PEND", "JCLLIB", "SET", "INCLUDE", "IF", "ELSE", "ENDIF",
    "OUTPUT", "COMMAND", "XMIT", "JCL",
];

pub struct JCLLexer {
    text: String,
    pos: usize,
    len: usize,
}

impl JCLLexer {
    pub fn new(text: impl Into<String>) -> Self {
        let text = text.into();
        let len = text.len();
        Self { text, pos: 0, len }
    }

    fn peek_byte(&self, offset: usize) -> u8 {
        let idx = self.pos + offset;
        if idx < self.len {
            self.text.as_bytes()[idx]
        } else {
            0
        }
    }

    fn advance(&mut self, n: usize) {
        self.pos = (self.pos + n).min(self.len);
    }

    fn skip_ws(&mut self) {
        while self.pos < self.len {
            let ch = self.peek_byte(0) as char;
            if ch == ' ' || ch == '\t' {
                self.advance(1);
            } else {
                break;
            }
        }
    }

    fn read_name(&mut self) -> String {
        let start = self.pos;
        while self.pos < self.len {
            let ch = self.peek_byte(0) as char;
            if ch.is_ascii_alphanumeric() || ch == '@' || ch == '#' || ch == '$' {
                self.advance(1);
            } else {
                break;
            }
        }
        self.text[start..self.pos].to_string()
    }

    fn read_number(&mut self) -> String {
        let start = self.pos;
        while self.pos < self.len {
            let ch = self.peek_byte(0) as char;
            if ch.is_ascii_digit() || ch == '.' {
                self.advance(1);
            } else {
                break;
            }
        }
        self.text[start..self.pos].to_string()
    }

    fn read_quoted(&mut self) -> String {
        let quote = self.peek_byte(0) as char;
        let start = self.pos;
        self.advance(1);
        while self.pos < self.len {
            let ch = self.peek_byte(0) as char;
            if ch == quote {
                self.advance(1);
                if self.pos < self.len && self.peek_byte(0) as char == quote {
                    self.advance(1);
                    continue;
                }
                break;
            }
            self.advance(1);
        }
        self.text[start..self.pos].to_string()
    }

    fn read_paren_qualifier(&mut self) -> String {
        if self.peek_byte(0) as char != '(' {
            return String::new();
        }
        let start = self.pos;
        self.advance(1);
        while self.pos < self.len && self.peek_byte(0) as char != ')' {
            self.advance(1);
        }
        if self.pos < self.len && self.peek_byte(0) as char == ')' {
            self.advance(1);
        }
        self.text[start..self.pos].to_string()
    }

    fn read_dsn(&mut self) -> (TokenKind, String) {
        let start = self.pos;
        if self.peek_byte(0) as char == '&' && self.peek_byte(1) as char == '&' {
            self.advance(2);
            let mut _body = self.read_name();
            while self.peek_byte(0) as char == '.' {
                self.advance(1);
                _body.push('.');
                _body.push_str(&self.read_name());
            }
            if self.peek_byte(0) as char == '(' {
                _body.push_str(&self.read_paren_qualifier());
            }
            return (TokenKind::TempDsn, self.text[start..self.pos].to_string());
        }

        let mut _body = self.read_name();
        while self.peek_byte(0) as char == '.' {
            self.advance(1);
            _body.push('.');
            _body.push_str(&self.read_name());
        }
        if self.peek_byte(0) as char == '(' {
            _body.push_str(&self.read_paren_qualifier());
        }
        (
            TokenKind::DatasetRef,
            self.text[start..self.pos].to_string(),
        )
    }

    pub fn tokenize_line(&mut self, line: &str, is_data_line: bool) -> Vec<Token> {
        self.text = line.to_string();
        self.pos = 0;
        self.len = line.len();
        let mut tokens: Vec<Token> = Vec::new();

        if is_data_line {
            return vec![Token {
                kind: TokenKind::DataLine,
                text: line.to_string(),
                pos: 0,
            }];
        }

        if line.trim() == "/*" {
            return vec![Token {
                kind: TokenKind::InstreamEnd,
                text: "/*".to_string(),
                pos: 0,
            }];
        }

        if line.starts_with("//") && line.len() >= 3 && line.as_bytes()[2] == b'*' {
            return vec![Token {
                kind: TokenKind::Comment,
                text: line.to_string(),
                pos: 0,
            }];
        }

        if line.starts_with("//") {
            tokens.push(Token {
                kind: TokenKind::SlashSlash,
                text: "//".to_string(),
                pos: 0,
            });
            self.pos = 2;
            self.skip_ws();
        }

        while self.pos < self.len {
            self.skip_ws();
            if self.pos >= self.len {
                break;
            }
            let start = self.pos;
            let ch = self.peek_byte(0) as char;

            match ch {
                '=' => {
                    tokens.push(Token {
                        kind: TokenKind::Equals,
                        text: "=".to_string(),
                        pos: start,
                    });
                    self.advance(1);
                }
                ',' => {
                    tokens.push(Token {
                        kind: TokenKind::Comma,
                        text: ",".to_string(),
                        pos: start,
                    });
                    self.advance(1);
                }
                '(' => {
                    tokens.push(Token {
                        kind: TokenKind::LParen,
                        text: "(".to_string(),
                        pos: start,
                    });
                    self.advance(1);
                }
                ')' => {
                    tokens.push(Token {
                        kind: TokenKind::RParen,
                        text: ")".to_string(),
                        pos: start,
                    });
                    self.advance(1);
                }
                '.' => {
                    tokens.push(Token {
                        kind: TokenKind::Dot,
                        text: ".".to_string(),
                        pos: start,
                    });
                    self.advance(1);
                }
                '&' if self.peek_byte(1) as char == '&' => {
                    let (kind, text) = self.read_dsn();
                    tokens.push(Token {
                        kind,
                        text,
                        pos: start,
                    });
                }
                '&' => {
                    self.advance(1);
                    let mut sym = String::from('&');
                    sym.push_str(&self.read_name());
                    while self.peek_byte(0) as char == '.' {
                        self.advance(1);
                        sym.push('.');
                        sym.push_str(&self.read_name());
                    }
                    if self.peek_byte(0) as char == '(' {
                        sym.push_str(&self.read_paren_qualifier());
                    }
                    tokens.push(Token {
                        kind: TokenKind::Ampersand,
                        text: sym,
                        pos: start,
                    });
                }
                '\'' | '"' => {
                    tokens.push(Token {
                        kind: TokenKind::Quoted,
                        text: self.read_quoted(),
                        pos: start,
                    });
                }
                '*' => {
                    tokens.push(Token {
                        kind: TokenKind::Star,
                        text: "*".to_string(),
                        pos: start,
                    });
                    self.advance(1);
                }
                _ if ch.is_ascii_digit() => {
                    tokens.push(Token {
                        kind: TokenKind::Number,
                        text: self.read_number(),
                        pos: start,
                    });
                }
                _ => {
                    let word = self.read_name();
                    if word.is_empty() {
                        self.advance(1);
                        continue;
                    }
                    let upper = word.to_uppercase();
                    if upper == "DUMMY" {
                        tokens.push(Token {
                            kind: TokenKind::Dummy,
                            text: word,
                            pos: start,
                        });
                    } else if OPERATIONS.contains(&upper.as_str())
                        && (tokens.is_empty()
                            || matches!(
                                tokens.last().map(|t| t.kind),
                                Some(TokenKind::SlashSlash)
                                    | Some(TokenKind::Name)
                                    | Some(TokenKind::Comma)
                            ))
                    {
                        let mut is_op = false;
                        if let Some(last) = tokens.last() {
                            if last.kind == TokenKind::SlashSlash {
                                is_op = true;
                            } else if last.kind == TokenKind::Name
                                && tokens.first().map(|t| t.kind) == Some(TokenKind::SlashSlash)
                                && tokens.len() <= 2
                            {
                                is_op = true;
                            }
                        }
                        if is_op || tokens.is_empty() {
                            tokens.push(Token {
                                kind: TokenKind::Operation,
                                text: upper,
                                pos: start,
                            });
                        } else {
                            tokens.push(Token {
                                kind: TokenKind::Name,
                                text: word,
                                pos: start,
                            });
                        }
                    } else if self.peek_byte(0) as char == '.' || self.peek_byte(0) as char == '(' {
                        let mut qual = word;
                        while self.peek_byte(0) as char == '.' {
                            self.advance(1);
                            qual.push('.');
                            qual.push_str(&self.read_name());
                        }
                        if self.peek_byte(0) as char == '(' {
                            qual.push_str(&self.read_paren_qualifier());
                        }
                        tokens.push(Token {
                            kind: TokenKind::DatasetRef,
                            text: qual,
                            pos: start,
                        });
                    } else {
                        tokens.push(Token {
                            kind: TokenKind::Name,
                            text: word,
                            pos: start,
                        });
                    }
                }
            }
        }

        tokens
    }
}
