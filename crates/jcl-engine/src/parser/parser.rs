//! Grammar-driven JCL parser (implements JCL.g4 productions).

use super::lexer::{JCLLexer, Token, TokenKind};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseParameter {
    pub name: Option<String>,
    pub value: String,
    pub raw: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseStatement {
    pub name: Option<String>,
    pub operation: String,
    pub parameters: Vec<ParseParameter>,
    pub raw: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseInstreamBlock {
    pub marker: ParseStatement,
    pub data_lines: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct ParseTree {
    pub comments: Vec<String>,
    pub statements: Vec<ParseItem>,
}

#[derive(Debug, Clone)]
pub enum ParseItem {
    Statement(ParseStatement),
    Instream(ParseInstreamBlock),
}

const JCL_OPERATIONS: &[&str] = &[
    "JOB", "EXEC", "DD", "PROC", "PEND", "JCLLIB", "SET", "INCLUDE", "IF", "ELSE", "ENDIF",
    "OUTPUT", "COMMAND", "XMIT", "JCL",
];

pub struct JCLParser {
    lexer: JCLLexer,
}

impl Default for JCLParser {
    fn default() -> Self {
        Self::new()
    }
}

impl JCLParser {
    pub fn new() -> Self {
        Self {
            lexer: JCLLexer::new(""),
        }
    }

    pub fn parse_parameters(
        &self,
        tokens: &[Token],
        start: usize,
    ) -> (Vec<ParseParameter>, usize) {
        let mut params = Vec::new();
        let mut i = start;
        let n = tokens.len();

        while i < n {
            if tokens[i].kind == TokenKind::Comma {
                i += 1;
                continue;
            }
            let (param, next) = self.parse_parameter(tokens, i);
            i = next;
            if let Some(p) = param {
                params.push(p);
            }
        }
        (params, i)
    }

    fn parse_parameter(
        &self,
        tokens: &[Token],
        i: usize,
    ) -> (Option<ParseParameter>, usize) {
        let n = tokens.len();
        if i >= n {
            return (None, i);
        }

        if i + 1 < n
            && tokens[i].kind == TokenKind::Name
            && tokens[i + 1].kind == TokenKind::Equals
        {
            let name = tokens[i].text.clone();
            let mut idx = i + 2;
            let value = if idx < n && tokens[idx].kind == TokenKind::Comma {
                idx += 1;
                String::new()
            } else {
                let (v, next) = self.parse_value(tokens, idx);
                idx = next;
                v
            };
            let raw = if value.is_empty() {
                format!("{name}=")
            } else {
                format!("{name}={value}")
            };
            return (
                Some(ParseParameter {
                    name: Some(name),
                    value,
                    raw,
                }),
                idx,
            );
        }

        let (value, idx) = self.parse_value(tokens, i);
        (
            Some(ParseParameter {
                name: None,
                value: value.clone(),
                raw: value,
            }),
            idx,
        )
    }

    fn parse_value(&self, tokens: &[Token], i: usize) -> (String, usize) {
        let n = tokens.len();
        if i >= n {
            return (String::new(), i);
        }

        let tok = &tokens[i];
        if tok.kind == TokenKind::LParen {
            let mut parts = vec!["(".to_string()];
            let mut idx = i + 1;
            while idx < n && tokens[idx].kind != TokenKind::RParen {
                if tokens[idx].kind == TokenKind::Comma {
                    parts.push(",".to_string());
                    idx += 1;
                    continue;
                }
                let (val, next) = self.parse_value(tokens, idx);
                parts.push(val);
                idx = next;
            }
            if idx < n && tokens[idx].kind == TokenKind::RParen {
                parts.push(")".to_string());
                idx += 1;
            }
            return (parts.join(""), idx);
        }

        if tok.kind == TokenKind::Name {
            let mut parts = vec![tok.text.clone()];
            let mut idx = i + 1;
            while idx < n {
                if tokens[idx].kind == TokenKind::Dot {
                    if idx + 1 < n && tokens[idx + 1].kind == TokenKind::Name {
                        parts.push(".".to_string());
                        parts.push(tokens[idx + 1].text.clone());
                        idx += 2;
                        continue;
                    }
                    break;
                } else if tokens[idx].kind == TokenKind::LParen {
                    let (inner, next) = self.parse_value(tokens, idx);
                    parts.push(inner);
                    idx = next;
                    continue;
                } else {
                    break;
                }
            }
            return (parts.join(""), idx);
        }

        if matches!(
            tok.kind,
            TokenKind::Quoted
                | TokenKind::TempDsn
                | TokenKind::DatasetRef
                | TokenKind::Star
                | TokenKind::Dummy
                | TokenKind::Number
                | TokenKind::Ampersand
        ) {
            return (tok.text.clone(), i + 1);
        }

        (tok.text.clone(), i + 1)
    }

    pub fn parse_statement(&mut self, line: &str) -> Option<ParseStatement> {
        let tokens = self.lexer.tokenize_line(line, false);
        if tokens.is_empty() {
            return None;
        }
        if tokens[0].kind == TokenKind::Comment {
            return None;
        }

        let mut name: Option<String> = None;
        let mut operation = String::new();
        let mut idx = 0usize;

        if tokens[idx].kind == TokenKind::SlashSlash {
            idx += 1;
        }

        if idx + 1 < tokens.len()
            && tokens[idx + 1].kind == TokenKind::Name
            && tokens[idx + 1].text.to_uppercase() == "EXEC"
            && matches!(
                tokens[idx].kind,
                TokenKind::Name | TokenKind::Operation | TokenKind::Dummy
            )
        {
            name = Some(tokens[idx].text.clone());
            idx += 2;
            let (params, _) = self.parse_parameters(&tokens, idx);
            return Some(ParseStatement {
                name,
                operation: "EXEC".to_string(),
                parameters: params,
                raw: line.to_string(),
            });
        }

        if idx + 1 < tokens.len()
            && matches!(
                tokens[idx].kind,
                TokenKind::Name | TokenKind::Operation | TokenKind::Dummy
            )
        {
            let next_op = tokens[idx + 1].text.to_uppercase();
            if JCL_OPERATIONS.contains(&next_op.as_str()) && next_op != "EXEC" {
                name = Some(tokens[idx].text.clone());
                idx += 2;
                let (params, _) = self.parse_parameters(&tokens, idx);
                return Some(ParseStatement {
                    name,
                    operation: next_op,
                    parameters: params,
                    raw: line.to_string(),
                });
            }
        }

        if idx < tokens.len() && tokens[idx].kind == TokenKind::Name {
            if idx + 1 < tokens.len() && tokens[idx + 1].kind == TokenKind::Operation {
                name = Some(tokens[idx].text.clone());
                idx += 1;
            } else if ["JOB", "EXEC", "DD", "PROC", "JCLLIB", "SET", "INCLUDE"]
                .contains(&tokens[idx].text.to_uppercase().as_str())
            {
                operation = tokens[idx].text.to_uppercase();
                idx += 1;
            } else {
                name = Some(tokens[idx].text.clone());
                idx += 1;
            }
        }

        if operation.is_empty() && idx < tokens.len() && tokens[idx].kind == TokenKind::Operation {
            operation = tokens[idx].text.clone();
            idx += 1;
        }

        let (params, _) = self.parse_parameters(&tokens, idx);
        Some(ParseStatement {
            name,
            operation,
            parameters: params,
            raw: line.to_string(),
        })
    }

    pub fn parse_file(&mut self, lines: &[(String, String)]) -> ParseTree {
        let mut tree = ParseTree::default();
        let mut i = 0usize;
        while i < lines.len() {
            let (kind, text) = &lines[i];
            match kind.as_str() {
                "comment" => {
                    tree.comments.push(text.clone());
                    i += 1;
                }
                "instream_start" => {
                    let marker = self
                        .parse_statement(text)
                        .unwrap_or_else(|| ParseStatement {
                            name: None,
                            operation: "DD".to_string(),
                            parameters: Vec::new(),
                            raw: text.clone(),
                        });
                    let mut block = ParseInstreamBlock {
                        marker,
                        data_lines: Vec::new(),
                    };
                    i += 1;
                    while i < lines.len() {
                        let (dk, dt) = &lines[i];
                        if dk == "instream_end" {
                            i += 1;
                            break;
                        }
                        if dk == "statement" || dk == "instream_start" {
                            break;
                        }
                        if dk == "instream_data" {
                            block.data_lines.push(dt.clone());
                        }
                        i += 1;
                    }
                    tree.statements.push(ParseItem::Instream(block));
                }
                "statement" => {
                    if let Some(stmt) = self.parse_statement(text) {
                        tree.statements.push(ParseItem::Statement(stmt));
                    }
                    i += 1;
                }
                _ => {
                    i += 1;
                }
            }
        }
        tree
    }
}
