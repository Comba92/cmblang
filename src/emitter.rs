use crate::*;
use std::{collections::HashMap};

#[derive(Default)]
struct Emitter {
    out: String,
    tmp_counter: usize,
    block_exprs: HashMap<ExprId, usize>,
}
impl Emitter {
    fn push<S: AsRef<str>>(&mut self, s: S) {
        self.out.push_str(s.as_ref());
    }

    fn pop(&mut self) {
        self.out.pop();
    }

    fn name(&mut self, ident: IdentId, ast: &TypedAst) {
        self.name_new(ast.ast.get_str(ident));
    }

    fn name_new(&mut self, s: &str) {
        self.push("_cmb_");
        self.push(s);
    }

    fn name_tmp(&mut self, id: usize) {
        self.push("_cmbtmp_");
        self.push(id.to_string());
    }

    fn tmp(&mut self) -> usize {
        self.tmp_counter += 1;
        self.tmp_counter - 1
    }

    // fn emit_type(&mut self, annot_id: TyAnnotId, name: Option<IdentId>, ast: &Ast) {
    //     match ast.get_annot(annot_id) {
    //         TyAnnot::Type { name, .. } => {
    //             self.push(ast.get_str(*name));
    //         }

    //         // TODO: arrays are a problem.
    //         // if it is a variable declaration, the type goes before the name, and the square brackets go after the name.
    //         // we have to emit the type and the name together!
    //         TyAnnot::Array { inner, size } => {
    //             todo!("arrays not implemented")
    //         }

    //         // expecting this to be a function pointer, needs the name like arrays too!
    //         // remember: ret_ty (*name) (params)
    //         TyAnnot::Func { params, ret } => {
    //             todo!("function pointers not implemented")
    //         }

    //         TyAnnot::Tuple(list) => todo!("tuples not supported"),
    //     }
    // }

    fn emit_type(&mut self, ty_id: TypeId, name: Option<IdentId>, ast: &TypedAst) {
        match ast.get_type(ty_id) {
            Type::Void => self.push("void"),
            Type::Bool | Type::Int => self.push("int"),
            Type::Float => self.push("float"),
            Type::UserDef { args, name } => {
                let info = ast.structs_instances.get(&ty_id).expect("struct should be an instance");
                self.push("struct ");
                self.name(info.name, ast);
            }
            Type::Func { params, ret } => {
                let info = ast.funcs_instances.get(&ty_id).expect("function should be an instance");
                self.emit_type(info.ret, None, ast);
                self.push("(*");
                self.name(info.name, ast);
                self.push(")(");
                for param in &info.params {
                    self.emit_type(*param, None, ast);
                    self.push(",");
                }
                self.pop();
                self.push(")");
            }

            t => panic!("not expecting to emit type {t:?}"),
        }
    }

    fn emit_stmt(&mut self, id: StmtId, ast: &TypedAst) {
        match ast.ast.get_stmt(id) {
            Stmt::VarDecl(content) => {
                self.emit_type(
                    *ast.expr_types.get(&content.rhs).expect("expression should have type"),
                    Some(content.name),
                    ast,
                );
                self.push(" ");
                self.name(content.name, ast);
                self.push("=");
                self.emit_expr(content.rhs, ast);
            }

            Stmt::FuncDecl(_) => {}
            Stmt::StructDecl(_) => {}

            Stmt::Break => self.push("break"),
            Stmt::Continue => self.push("continue"),

            Stmt::Return(e) => {
                self.push("return ");
                self.emit_expr(*e, ast);
            }
            Stmt::Expr(e) => self.emit_expr(*e, ast),
        }

        self.push(";\n");
    }

    fn emit_block(&mut self, block: &Block, ast: &TypedAst) {
        self.push("{\n");
        for stmt_id in block.iter_all() {
            self.emit_stmt(*stmt_id, ast);
        }
        self.push("}\n");
    }

    fn emit_tmp_block(&mut self, id: ExprId, block: &Block, ast: &TypedAst) {
        if block.last.is_none() {
            // no point in assignin to a temp, as there is no return value
            self.emit_block(block, ast);
            return;
        }

        let tmp = self.tmp();
        self.block_exprs.insert(id, tmp);

        let ty = ast.expr_types.get(&id).expect("expression should have type");
        self.emit_type(*ty, None, ast);
        self.name_tmp(tmp);
        self.push(";\n");

        self.push("{\n");
        for stmt_id in block.list.iter() {
            self.emit_stmt(*stmt_id, ast);
        }

        match ast.ast.get_stmt(block.last.unwrap()) {
            Stmt::Expr(expr_id) => {
                // return might be another block recursively
                self.emit_blocks_if_any(id, ast);

                self.name_tmp(tmp);
                self.push("=");
                self.emit_expr(*expr_id, ast);
            }
            _ => self.emit_stmt(block.last.unwrap(), ast),
        }

        self.push("}\n");
    }

    fn emit_blocks_if_any(&mut self, id: ExprId, ast: &TypedAst) {
        match ast.ast.get_expr(id) {
            Expr::Empty => {}
            Expr::BoolLiteral(_) => {}
            Expr::IntLiteral(_) => {}
            Expr::FloatLiteral(_) => {}
            Expr::Variable(_) => {}

            Expr::Grouping(expr) => self.emit_blocks_if_any(*expr, ast),

            Expr::Unary { rhs, .. } => self.emit_blocks_if_any(*rhs, ast),

            Expr::Binary { lhs, rhs, .. } => {
                self.emit_blocks_if_any(*lhs, ast);
                self.emit_blocks_if_any(*rhs, ast);
            }
            Expr::Ternary {
                cond,
                first,
                second,
            } => {
                self.emit_blocks_if_any(*cond, ast);
                self.emit_blocks_if_any(*first, ast);
                self.emit_blocks_if_any(*second, ast);
            }

            Expr::Call { callee, args } => {
                self.emit_blocks_if_any(*callee, ast);
                for arg in args {
                    self.emit_blocks_if_any(*arg, ast);
                }
            }

            Expr::StructLiteral(name, fields) => {
                for field in fields {
                    self.emit_blocks_if_any(field.1, ast);
                }
            }

            Expr::Indexing { src, idx } => {
                self.emit_blocks_if_any(*src, ast);
                self.emit_blocks_if_any(*idx, ast);
            }

            Expr::Member { src, member } => self.emit_blocks_if_any(*src, ast),

            Expr::Return(e) => self.emit_blocks_if_any(*e, ast),

            // TODO: C doesn't allow block expressions.
            // it's easy to deal with, tho.
            // declare the variable earlier
            // emit the block statement
            // assign the variable on the last expression of the block
            // only problem is the outstide variable can be shadowed inside the block; just add some prefix to the outside variable.
            Expr::Block(block) => {
                self.emit_tmp_block(id, block, ast);
            }

            Expr::IfElse {
                cond,
                first,
                second,
            } => {}

            Expr::While { cond, code } => {}
        }
    }

    fn emit_expr(&mut self, id: ExprId, ast: &TypedAst) {
        if let Some(tmp_id) = self.block_exprs.get(&id) {
            todo!()
        } else {
            self.emit_blocks_if_any(id, ast);
            self.emit_expr_rec(id, ast);
        }
    }

    fn emit_expr_rec(&mut self, id: ExprId, ast: &TypedAst) {
        match ast.ast.get_expr(id) {
            Expr::Empty => {}
            Expr::BoolLiteral(b) => self.push(if *b { "1" } else { "0" }),
            Expr::IntLiteral(n) => self.push(&n.to_string()),
            Expr::FloatLiteral(f) => self.push(&f.to_string()),

            Expr::Variable(v) => self.name(*v, ast),

            Expr::Grouping(expr) => {
                self.push("(");
                self.emit_expr(*expr, ast);
                self.push(")");
            }

            Expr::Unary { op, rhs } => {
                self.push(op.to_c_op().expect("illegal C operator"));
                self.emit_expr(*rhs, ast);
            }

            Expr::Binary { op, lhs, rhs } => {
                self.emit_expr(*lhs, ast);
                self.push(op.to_c_op().expect("illegal C operator"));
                self.emit_expr(*rhs, ast);
            }
            Expr::Ternary {
                cond,
                first,
                second,
            } => {
                self.emit_expr(*cond, ast);
                self.push("?");
                self.emit_expr(*first, ast);
                self.push(":");
                self.emit_expr(*second, ast);
            }

            Expr::Call { callee, args } => {
                self.emit_expr(*callee, ast);

                self.push("(");
                for arg in args {
                    self.emit_expr(*arg, ast);
                    self.push(",");
                }
                self.push(")");
            }

            Expr::Indexing { src, idx } => {
                self.emit_expr(*src, ast);
                self.push("[");
                self.emit_expr(*idx, ast);
                self.push("]");
            }

            Expr::Member { src, member } => todo!("structs not implemented"),

            // TODO: if else and while should be handled the same as blocks
            Expr::IfElse { cond, first, second } => {
                self.push("if(");
                self.emit_expr(*cond, ast);
                self.push(")");
                self.emit_expr(*first, ast);

                if let Some(second) = second {
                    self.push("else");
                    self.emit_expr(*second, ast);
                }
            }

            Expr::While { cond, code } => {
                self.push("while(");
                self.emit_expr(*cond, ast);
                self.push(")");
                self.emit_expr(*code, ast);
            }

            Expr::StructLiteral(name, fields) => {
                self.push("(");
                self.name(*name, ast);
                self.push(") {");
                for (name, val) in fields {
                    self.push(".");
                    self.name(*name, ast);
                    self.push("=");
                    self.emit_expr(*val, ast);
                    self.push(",");
                }
                self.pop();
                self.push("}");
            }

            // TODO: C doesn't allow block expressions.
            // it's easy to deal with, tho.
            // declare the variable earlier
            // emit the block statement
            // assign the variable on the last expression of the block
            // only problem is the outstide variable can be shadowed inside the block; just add some prefix to the outside variable.
            Expr::Block(block) => self.emit_block(block, ast),
        }
    }
}

pub fn emit(ast: Ast, tc: Typechecker) -> String {
    let mut e = Emitter::default();
    let tast = &TypedAst::new(ast, tc);

    // first, forward declare all structs
    for (id, (ty_id, strct)) in tast.structs_instances.iter().enumerate() {
        e.push("struct ");
        e.name(strct.name, tast);
        e.push(";\n");
    }

    // second, define all structs
    // TODO: this needs topological sorting
    for (id, (ty_id, strct)) in tast.structs_instances.iter().enumerate() {
        e.push("struct ");
        e.name(strct.name, tast);

        e.push("{");

        for field in &strct.fields {
            e.emit_type(field.1, Some(field.0), tast);
            e.push(";");
        }
        if strct.fields.len() > 0 {
            e.pop();
        }

        e.push("};\n");
    }

    // third, forward declare all funcs
    for (id, (ty_id, func)) in tast.funcs_instances.iter().enumerate() {
        e.emit_type(func.ret, None, tast);
        e.push(" ");
        e.name_new("func");
        e.push("(");

        for param in &func.params {
            e.emit_type(*param, None, tast);
            e.push(",");
        }
        if func.params.len() > 0 {
            e.pop();
        }

        e.push(");\n");
    }

    // fourth, forward declare all global vars
    // TODO: define them as the first instructions of main function
    // or else put them in another function thats called by main
    for stmt_id in &tast.ast.global_stmts {
        match tast.ast.get_stmt(*stmt_id) {
            Stmt::VarDecl(content) => {
                e.emit_type(*tast.expr_types.get(&content.rhs).expect("expression should have type"), Some(content.name), tast);
                e.push(";\n");
            }

            _ => {}
        }
    }

    // fifth, define all funcs
    for (id, (ty_id, func)) in tast.funcs_instances.iter().enumerate() {
        e.emit_type(func.ret, None, tast);
        e.name_new("func");
        e.push("(");

        for param in &func.params {
            e.emit_type(*param, None, tast);
            e.push(",");
        }
        if func.params.len() > 0 {
            e.out.pop();
        }

        e.push(");\n");
        e.push("{");

        for stmt_id in &func.body.list {
            e.emit_stmt(*stmt_id, tast);
        }

        e.push("}\n");
    }

    e.out
}
