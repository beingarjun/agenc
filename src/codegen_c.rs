use crate::ast::*;

// Very simple C emitter: numbers are doubles; bools are 0/1; nil => 0.
// Variables become local C variables inside a single function scope via blocks.
// Functions map to C functions `double <name>(double a, double b, ...)`.
// "print(x)" maps to printf("%.0f\n", x) for integers or "%.6g" logic (simplified).

pub fn emit_c(p: &Program) -> String {
    let mut s = String::new();
    s.push_str("#include <stdio.h>\n#include <math.h>\n#include <stdbool.h>\n\ntypedef double num;\n\n");
    // declare print
    s.push_str("static inline void agen_print(num x){ if (fabs(x - (long long)x) < 1e-9) printf(\"%lld\\n\", (long long)x); else printf(\"%g\\n\", x); }\n\n");

    for f in &p.funs {
        s.push_str(&format!("static num {}(", f.name));
        for (i, _) in f.params.iter().enumerate() {
            if i>0 { s.push_str(", "); }
            s.push_str(&format!("num a{}", i));
        }
        s.push_str("){\n");
        // emit body with a small environment
        s.push_str(&emit_block(&f.body, 1, &f.params));
        s.push_str("}\n\n");
    }

    // main for top-level statements
    s.push_str("int main(){\n");
    let body = Stmt::Block(p.stmts.clone());
    s.push_str(&emit_block(&body, 1, &Vec::new()));
    s.push_str("return 0;}\n");
    s
}

fn indent(n: usize) -> String { "    ".repeat(n) }

fn emit_block(s: &Stmt, ind: usize, params: &Vec<String>) -> String {
    match s {
        Stmt::Block(stmts) => {
            let mut out = String::new();
            out.push_str(&indent(ind)); out.push_str("{\n");
            for st in stmts { out.push_str(&emit_block(st, ind+1, params)); }
            out.push_str(&indent(ind)); out.push_str("}\n");
            out
        }
        Stmt::Expr(e) => { format!("{}{};\n", indent(ind), emit_expr(e, params)) }
        Stmt::Let{ name, init } => {
            let val = init.as_ref().map(|e| emit_expr(e, params)).unwrap_or("0".into());
            format!("{}num {} = {};\n", indent(ind), name, val)
        }
        Stmt::Assign{ name, expr } => {
            let val = emit_expr(expr, params);
            format!("{}{} = {};\n", indent(ind), name, val)
        }
        Stmt::Return(e) => {
            if let Some(ex) = e { format!("{}return {};\n", indent(ind), emit_expr(ex, params)) } else { format!("{}return 0;\n", indent(ind)) }
        }
        Stmt::If{ cond, then_branch, else_branch } => {
            let mut out = String::new();
            out.push_str(&format!("{}if ({}) {{\n", indent(ind), emit_expr(cond, params)));
            out.push_str(&emit_block(then_branch, ind+1, params));
            out.push_str(&format!("{}}}", indent(ind)));
            if let Some(eb) = else_branch {
                out.push_str(" else {\n");
                out.push_str(&emit_block(eb, ind+1, params));
                out.push_str(&format!("{}}}\n", indent(ind)));
            } else { out.push_str("\n"); }
            out
        }
        Stmt::While{ cond, body } => {
            let mut out = String::new();
            out.push_str(&format!("{}while ({}) {{\n", indent(ind), emit_expr(cond, params)));
            out.push_str(&emit_block(body, ind+1, params));
            out.push_str(&format!("{}}}\n", indent(ind)));
            out
        }
    }
}

fn emit_expr(e: &Expr, params: &Vec<String>) -> String {
    match e {
        Expr::Number(n) => format!("{}", n),
        Expr::Bool(b) => if *b { "1".into() } else { "0".into() },
        Expr::Nil => "0".into(),
        Expr::Var(name) => {
            // parameter mapping: a0..an
            if let Some(pos) = params.iter().position(|p| p == name) {
                format!("a{}", pos)
            } else {
                name.clone()
            }
        }
        Expr::Unary{ op, rhs } => {
            let r = emit_expr(rhs, params);
            match op {
                UnaryOp::Neg => format!("-({})", r),
                UnaryOp::Not => format!("(!({}))", r),
            }
        }
        Expr::Binary{ op, lhs, rhs } => {
            let l = emit_expr(lhs, params); let r = emit_expr(rhs, params);
            match op {
                BinaryOp::Add => format!("(({}) + ({}))", l, r),
                BinaryOp::Sub => format!("(({}) - ({}))", l, r),
                BinaryOp::Mul => format!("(({}) * ({}))", l, r),
                BinaryOp::Div => format!("(({}) / ({}))", l, r),
                BinaryOp::Lt  => format!("(({}) < ({}))", l, r),
                BinaryOp::Le  => format!("(({}) <= ({}))", l, r),
                BinaryOp::Gt  => format!("(({}) > ({}))", l, r),
                BinaryOp::Ge  => format!("(({}) >= ({}))", l, r),
                BinaryOp::Eq  => format!("(({}) == ({}))", l, r),
                BinaryOp::Neq => format!("(({}) != ({}))", l, r),
            }
        }
        Expr::Call{ callee, args } => {
            if callee == "print" {
                format!("(agen_print({}), 0)", emit_expr(&args[0], params))
            } else {
                let mut s = format!("{}(", callee);
                for (i,a) in args.iter().enumerate() {
                    if i>0 { s.push_str(", "); }
                    s.push_str(&emit_expr(a, params));
                }
                s.push(')');
                s
            }
        }
    }
}
