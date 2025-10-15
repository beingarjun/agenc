#[derive(Debug, Clone)]
pub enum Expr {
    Number(f64),
    Bool(bool),
    Nil,
    Var(String),
    Unary{op: UnaryOp, rhs: Box<Expr>},
    Binary{op: BinaryOp, lhs: Box<Expr>, rhs: Box<Expr>},
    Call{callee: String, args: Vec<Expr>},
}

#[derive(Debug, Clone, Copy)]
pub enum UnaryOp { Neg, Not }

#[derive(Debug, Clone, Copy)]
pub enum BinaryOp { Add, Sub, Mul, Div, Lt, Le, Gt, Ge, Eq, Neq }

#[derive(Debug, Clone)]
pub enum Stmt {
    Expr(Expr),
    Let{ name: String, init: Option<Expr> },
    Assign{ name: String, expr: Expr },
    Return(Option<Expr>),
    If{ cond: Expr, then_branch: Box<Stmt>, else_branch: Option<Box<Stmt>> },
    While{ cond: Expr, body: Box<Stmt> },
    Block(Vec<Stmt>),
}

#[derive(Debug, Clone)]
pub struct FunDecl {
    pub name: String,
    pub params: Vec<String>,
    pub body: Stmt,
}

#[derive(Debug, Clone)]
pub struct Program {
    pub funs: Vec<FunDecl>,
    pub stmts: Vec<Stmt>, // top-level
}
