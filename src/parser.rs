use crate::lexer::{Tok, TokKind};
use crate::ast::*;

pub struct Parser { toks: Vec<Tok>, i: usize }

impl Parser {
    pub fn new(toks: Vec<Tok>) -> Self { Self{ toks, i:0 } }
    fn peek(&self) -> &Tok { &self.toks[self.i] }
    fn next(&mut self) -> &Tok { let t=&self.toks[self.i]; self.i+=1; t }
    fn expect(&mut self, k: TokKind) -> Result<(), String> {
        if std::mem::discriminant(&self.peek().k) == std::mem::discriminant(&k) { self.i+=1; Ok(()) }
        else { return Err(format!("Expected {:?} at index {} but found {:?}", k, self.i, self.peek().k.clone())); }
    }

    pub fn parse_program(&mut self) -> Result<Program, String> {
        let mut funs = Vec::new();
        let mut stmts = Vec::new();
        while !matches!(self.peek().k, TokKind::Eof) {
            if matches!(self.peek().k, TokKind::Fun) { funs.push(self.fun_decl()?); }
            else { stmts.push(self.statement()?); }
        }
        Ok(Program{ funs, stmts })
    }

    fn fun_decl(&mut self) -> Result<FunDecl, String> {
        self.expect(TokKind::Fun)?;
        let name = if let TokKind::Ident(s) = self.next().k.clone() { s } else { return Err("Expected function name".into()); };
        self.expect(TokKind::LParen)?;
        let mut params = Vec::new();
        if !matches!(self.peek().k, TokKind::RParen) {
            loop {
                if let TokKind::Ident(s) = self.next().k.clone() { params.push(s); } else { return Err("Expected parameter".into()); }
                if matches!(self.peek().k, TokKind::Comma) { self.next(); continue; } else { break; }
            }
        }
        self.expect(TokKind::RParen)?;
        let body = self.block()?;
        Ok(FunDecl{ name, params, body })
    }

    fn block(&mut self) -> Result<Stmt, String> {
        self.expect(TokKind::LBrace)?;
        let mut ss = Vec::new();
        while !matches!(self.peek().k, TokKind::RBrace) {
            ss.push(self.statement()?);
        }
        self.expect(TokKind::RBrace)?;
        Ok(Stmt::Block(ss))
    }

    fn statement(&mut self) -> Result<Stmt, String> {
        match &self.peek().k {
            TokKind::Let | TokKind::Var => self.var_decl(),
            TokKind::Return => { 
                self.next();
                if !matches!(self.peek().k, TokKind::Semicolon) { 
                    let e=self.expression()?; self.expect(TokKind::Semicolon)?; Ok(Stmt::Return(Some(e))) 
                } else { self.expect(TokKind::Semicolon)?; Ok(Stmt::Return(None)) }
            }
            TokKind::If => self.if_stmt(),
            TokKind::While => self.while_stmt(),
            TokKind::LBrace => self.block(),
            TokKind::Print => {
                // print(expr);
                self.next();
                self.expect(TokKind::LParen)?;
                let e = self.expression()?;
                self.expect(TokKind::RParen)?;
                self.expect(TokKind::Semicolon)?;
                Ok(Stmt::Expr(Expr::Call{ callee: "print".to_string(), args: vec![e] }))
            }
            _ => {
                if matches!(self.peek().k, TokKind::Ident(ref s) if s=="print") {
                    self.next();
                    self.expect(TokKind::LParen)?; let e = self.expression()?; self.expect(TokKind::RParen)?; self.expect(TokKind::Semicolon)?;
                    Ok(Stmt::Expr(Expr::Call{ callee: "print".to_string(), args: vec![e] }))
                } else {
                    // parse expression, but if it's a simple var and followed by '=', handle assignment
                    let e = self.expression()?;
                    if let Expr::Var(name) = e {
                        if matches!(self.peek().k, TokKind::Eq) {
                            self.next();
                            let rhs = self.expression()?;
                            self.expect(TokKind::Semicolon)?;
                            return Ok(Stmt::Assign{ name, expr: rhs });
                        } else {
                            self.expect(TokKind::Semicolon)?; return Ok(Stmt::Expr(Expr::Var(name)));
                        }
                    }
                    self.expect(TokKind::Semicolon)?; Ok(Stmt::Expr(e))
                }
            }
        }
    }

    fn var_decl(&mut self) -> Result<Stmt, String> {
        let _mutable = matches!(self.peek().k, TokKind::Var);
        self.next();
        let name = if let TokKind::Ident(s) = self.next().k.clone() { s } else { return Err("Expected variable name".into()); };
        let init = if matches!(self.peek().k, TokKind::Eq) { self.next(); Some(self.expression()?) } else { None };
        self.expect(TokKind::Semicolon)?;
        Ok(Stmt::Let{ name, init })
    }

    fn if_stmt(&mut self) -> Result<Stmt, String> {
        self.expect(TokKind::If)?;
        self.expect(TokKind::LParen)?; let cond = self.expression()?; self.expect(TokKind::RParen)?;
        let then_branch = Box::new(self.statement()?);
        let else_branch = if matches!(self.peek().k, TokKind::Else) { self.next(); Some(Box::new(self.statement()?)) } else { None };
        Ok(Stmt::If{ cond, then_branch, else_branch })
    }

    fn while_stmt(&mut self) -> Result<Stmt, String> {
        self.expect(TokKind::While)?;
        self.expect(TokKind::LParen)?; let cond = self.expression()?; self.expect(TokKind::RParen)?;
        let body = Box::new(self.statement()?);
        Ok(Stmt::While{ cond, body })
    }

    fn expression(&mut self) -> Result<Expr, String> { self.equality() }

    fn equality(&mut self) -> Result<Expr, String> {
        let mut expr = self.comparison()?;
        loop {
            match self.peek().k {
                TokKind::EqEq => { self.next(); expr = Expr::Binary{ op: BinaryOp::Eq, lhs: Box::new(expr), rhs: Box::new(self.comparison()?) }; }
                TokKind::BangEq => { self.next(); expr = Expr::Binary{ op: BinaryOp::Neq, lhs: Box::new(expr), rhs: Box::new(self.comparison()?) }; }
                _ => break,
            }
        }
        Ok(expr)
    }

    fn comparison(&mut self) -> Result<Expr, String> {
        let mut expr = self.term()?;
        loop {
            match self.peek().k {
                TokKind::Lt => { self.next(); expr = Expr::Binary{ op: BinaryOp::Lt, lhs: Box::new(expr), rhs: Box::new(self.term()?) }; }
                TokKind::Le => { self.next(); expr = Expr::Binary{ op: BinaryOp::Le, lhs: Box::new(expr), rhs: Box::new(self.term()?) }; }
                TokKind::Gt => { self.next(); expr = Expr::Binary{ op: BinaryOp::Gt, lhs: Box::new(expr), rhs: Box::new(self.term()?) }; }
                TokKind::Ge => { self.next(); expr = Expr::Binary{ op: BinaryOp::Ge, lhs: Box::new(expr), rhs: Box::new(self.term()?) }; }
                _ => break,
            }
        }
        Ok(expr)
    }

    fn term(&mut self) -> Result<Expr, String> {
        let mut expr = self.factor()?;
        loop {
            match self.peek().k {
                TokKind::Plus => { self.next(); expr = Expr::Binary{ op: BinaryOp::Add, lhs: Box::new(expr), rhs: Box::new(self.factor()?) }; }
                TokKind::Minus => { self.next(); expr = Expr::Binary{ op: BinaryOp::Sub, lhs: Box::new(expr), rhs: Box::new(self.factor()?) }; }
                _ => break,
            }
        }
        Ok(expr)
    }

    fn factor(&mut self) -> Result<Expr, String> {
        let mut expr = self.unary()?;
        loop {
            match self.peek().k {
                TokKind::Star => { self.next(); expr = Expr::Binary{ op: BinaryOp::Mul, lhs: Box::new(expr), rhs: Box::new(self.unary()?) }; }
                TokKind::Slash => { self.next(); expr = Expr::Binary{ op: BinaryOp::Div, lhs: Box::new(expr), rhs: Box::new(self.unary()?) }; }
                _ => break,
            }
        }
        Ok(expr)
    }

    fn unary(&mut self) -> Result<Expr, String> {
        match self.peek().k {
            TokKind::Minus => { self.next(); Ok(Expr::Unary{ op: UnaryOp::Neg, rhs: Box::new(self.unary()?) }) }
            TokKind::Bang => { self.next(); Ok(Expr::Unary{ op: UnaryOp::Not, rhs: Box::new(self.unary()?) }) }
            _ => self.call(),
        }
    }

    fn call(&mut self) -> Result<Expr, String> {
        let mut expr = self.primary()?;
        loop {
            match self.peek().k {
                TokKind::LParen => {
                    // Only allow calls like ident(...)
                    if let Expr::Var(name) = expr {
                        self.next(); // (
                        let mut args = Vec::new();
                        if !matches!(self.peek().k, TokKind::RParen) {
                            loop {
                                args.push(self.expression()?);
                                if matches!(self.peek().k, TokKind::Comma) { self.next(); continue; }
                                break;
                            }
                        }
                        self.expect(TokKind::RParen)?;
                        expr = Expr::Call{ callee: name, args };
                    } else {
                        return Err("Only simple function calls supported in MVP".into());
                    }
                }
                _ => break,
            }
        }
        Ok(expr)
    }

    fn primary(&mut self) -> Result<Expr, String> {
        match self.next().k.clone() {
            TokKind::Number(n) => Ok(Expr::Number(n)),
            TokKind::True => Ok(Expr::Bool(true)),
            TokKind::False => Ok(Expr::Bool(false)),
            TokKind::Nil => Ok(Expr::Nil),
            TokKind::Ident(s) => Ok(Expr::Var(s)),
            TokKind::LParen => { let e=self.expression()?; self.expect(TokKind::RParen)?; Ok(e) }
            other => Err(format!("Unexpected token in expression: {:?}", other)),
        }
    }
}
