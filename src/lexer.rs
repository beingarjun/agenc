#[derive(Debug, Clone, PartialEq)]
pub enum TokKind {
    Ident(String),
    Number(f64),
    True, False, Nil,
    Let, Var, Fun, Return, If, Else, While, For, Print,
    And, Or,
    LParen, RParen, LBrace, RBrace, Comma, Semicolon,
    Plus, Minus, Star, Slash,
    Bang, BangEq, Eq, EqEq,
    Lt, Le, Gt, Ge,
    Eof,
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct Tok { pub k: TokKind, pub line: usize, pub col: usize }

pub struct Lexer<'a> {
    src: &'a [u8],
    i: usize,
    line: usize,
    col: usize,
}

impl<'a> Lexer<'a> {
    pub fn new(s: &'a str) -> Self { Self{ src: s.as_bytes(), i:0, line:1, col:1 } }

    fn peek(&self) -> Option<u8> { self.src.get(self.i).copied() }
    fn bump(&mut self) -> Option<u8> {
        let b = self.src.get(self.i).copied();
        if let Some(bc) = b {
            self.i += 1;
            if bc == b'\n' { self.line += 1; self.col = 1; } else { self.col += 1; }
        }
        b
    }
    fn match_next(&mut self, c: u8) -> bool {
        if self.peek() == Some(c) { self.bump(); true } else { false }
    }

    fn skip_ws_comments(&mut self) {
        loop {
            match self.peek() {
                Some(b) if b.is_ascii_whitespace() => { self.bump(); },
                Some(b'/') => {
                    if self.src.get(self.i+1) == Some(&b'/') {
                        // line comment
                        while let Some(c) = self.peek() { self.bump(); if c == b'\n' { break; } }
                    } else if self.src.get(self.i+1) == Some(&b'*') {
                        // block comment
                        self.bump(); self.bump(); // consume /*
                        while !(self.peek()==Some(b'*') && self.src.get(self.i+1)==Some(&b'/')) {
                            if self.bump().is_none() { break; }
                        }
                        if self.peek()==Some(b'*') { self.bump(); self.bump(); } // */
                    } else { break; }
                }
                _ => break,
            }
        }
    }

    pub fn lex_all(&mut self) -> Result<Vec<Tok>, String> {
        let mut toks = Vec::new();
        loop {
            self.skip_ws_comments();
            let line = self.line; let col = self.col;
            let t = match self.bump() {
                None => Tok{ k: TokKind::Eof, line, col },
                Some(b'(')=> Tok{ k: TokKind::LParen, line, col },
                Some(b')')=> Tok{ k: TokKind::RParen, line, col },
                Some(b'{')=> Tok{ k: TokKind::LBrace, line, col },
                Some(b'}')=> Tok{ k: TokKind::RBrace, line, col },
                Some(b',')=> Tok{ k: TokKind::Comma, line, col },
                Some(b';')=> Tok{ k: TokKind::Semicolon, line, col },
                Some(b'+')=> Tok{ k: TokKind::Plus, line, col },
                Some(b'-')=> Tok{ k: TokKind::Minus, line, col },
                Some(b'*')=> Tok{ k: TokKind::Star, line, col },
                Some(b'/')=> Tok{ k: TokKind::Slash, line, col },
                Some(b'!')=> {
                    if self.match_next(b'='){ Tok{ k: TokKind::BangEq, line, col } } else { Tok{ k: TokKind::Bang, line, col } }
                }
                Some(b'=')=> {
                    if self.match_next(b'='){ Tok{ k: TokKind::EqEq, line, col } } else { Tok{ k: TokKind::Eq, line, col } }
                }
                Some(b'<')=> {
                    if self.match_next(b'='){ Tok{ k: TokKind::Le, line, col } } else { Tok{ k: TokKind::Lt, line, col } }
                }
                Some(b'>')=> {
                    if self.match_next(b'='){ Tok{ k: TokKind::Ge, line, col } } else { Tok{ k: TokKind::Gt, line, col } }
                }
                Some(c) if c.is_ascii_digit() => {
                    let mut s = String::new(); s.push(c as char);
                    while let Some(p) = self.peek() { if p.is_ascii_digit() || p==b'.' { s.push(self.bump().unwrap() as char); } else { break; } }
                    let n: f64 = s.parse().map_err(|_| format!("invalid number at {line}:{col}"))?;
                    Tok{ k: TokKind::Number(n), line, col }
                }
                Some(c) if c.is_ascii_alphabetic() || c==b'_' => {
                    let mut s = String::new(); s.push(c as char);
                    while let Some(p) = self.peek() { if p.is_ascii_alphanumeric() || p==b'_' { s.push(self.bump().unwrap() as char); } else { break; } }
                    let k = match s.as_str() {
                        "let"=>TokKind::Let, "var"=>TokKind::Var, "fun"=>TokKind::Fun,
                        "return"=>TokKind::Return, "if"=>TokKind::If, "else"=>TokKind::Else,
                        "while"=>TokKind::While, "for"=>TokKind::For, "true"=>TokKind::True,
                        "false"=>TokKind::False, "nil"=>TokKind::Nil, "and"=>TokKind::And,
                        "or"=>TokKind::Or, "print"=>TokKind::Print,
                        _ => TokKind::Ident(s)
                    };
                    Tok{ k, line, col }
                }
                Some(quote) if quote == b'"' => {
                    let mut s = String::new();
                    while let Some(p) = self.peek() {
                        self.bump();
                        if p == b'"' { break; }
                        if p == b'\\' {
                            if let Some(esc) = self.peek() { self.bump(); s.push(match esc { b'n'=>'\n', b't'=>'\t', b'"'=>'"', b'\\'=>'\\', _=>esc as char }); }
                        } else { s.push(p as char); }
                    }
                    Tok{ k: TokKind::Ident(s), line, col } // treat as identifier-like string for simplicity
                }
                Some(other) => { return Err(format!("Unexpected char '{}' at {line}:{col}", other as char)); }
            };
            let is_eof = matches!(&t.k, TokKind::Eof);
            toks.push(t);
            if is_eof { break; }
        }
        Ok(toks)
    }
}
