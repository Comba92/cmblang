use std::{collections::HashMap, sync::mpsc::Iter};
use crate::*;
use intern::*;

// TODO: spanned is retarded get rid of it
#[derive(Default)]
pub struct Ast {
    pub idents: StringInterner,
    pub exprs: Vec<Spanned<Expr>>,
    pub stmts: Vec<Spanned<Stmt>>,
    pub top_stmts: Vec<Spanned<TopStmt>>,
    pub annots: Vec<Spanned<TyAnnot>>,
}

impl Ast {
    // pub fn new(parser: Parser) -> Self {
    //     Self {
    //         idents: parser.idents,
    //         exprs: parser.exprs,
    //         stmts: parser.stmts,
    //         annots: parser.types,
    //         global_stmts: parser.global_stmts,
    //     }
    // }

    pub fn get_expr_n_span(&self, expr: ExprId) -> &Spanned<Expr> {
        &self.exprs[expr.0 as usize]
    }

    pub fn get_stmt_n_span(&self, stmt: StmtId) -> &Spanned<Stmt> {
        &self.stmts[stmt.0 as usize]
    }

    pub fn get_top_stmt_n_span(&self, stmt: TopStmtId) -> &Spanned<TopStmt> {
        &self.top_stmts[stmt.0 as usize]
    }

    pub fn get_annot_n_span(&self, annot: TyAnnotId) -> &Spanned<TyAnnot> {
        &self.annots[annot.0 as usize]
    }

    pub fn get_expr(&self, expr: ExprId) -> &Expr {
        &self.exprs[expr.0 as usize].0
    }

    pub fn get_stmt(&self, stmt: StmtId) -> &Stmt {
        &self.stmts[stmt.0 as usize].0
    }

    pub fn get_annot(&self, annot: TyAnnotId) -> &TyAnnot {
        &self.annots[annot.0 as usize].0
    }

    pub fn get_stmt_mut(&mut self, id: StmtId) -> &mut Stmt {
        &mut self.stmts[id.0 as usize].0
    }

    pub fn get_str(&self, ident: IdentId) -> &str {
        self.idents.get(ident.0)
    }

    pub fn add_ident(&mut self, s: &str) -> IdentId {
        IdentId(self.idents.add(s))
    }

    pub fn add_ty_annot(&mut self, ty: TyAnnot, s: Span) -> TyAnnotId {
        let id = self.annots.len();
        self.annots.push((ty, s));
        TyAnnotId(id as Id)
    }

    pub fn add_stmt(&mut self, stmt: Stmt, s: Span) -> StmtId {
        let id = self.stmts.len();
        self.stmts.push((stmt, s));
        StmtId(id as Id)
    }

    pub fn add_top_stmt(&mut self, stmt: TopStmt, s: Span) -> TopStmtId {
        let id = self.stmts.len();
        self.top_stmts.push((stmt, s));
        TopStmtId(id as Id)
    }

    pub fn add_expr(&mut self, expr: Expr, s: Span) -> ExprId {
        let id = self.exprs.len();
        self.exprs.push((expr, s));
        ExprId(id as Id)
    }

    pub fn iter_top_stmts_ids(&self) -> impl Iterator<Item = TopStmtId> {
        (0..self.top_stmts.len()).map(|x| TopStmtId(x as Id))
    }

    // pub fn add_expr(&mut self, expr: Expr) -> ExprId {
    //     let id = self.exprs.len();
    //     self.exprs.push((expr, Span { start: 0, end: 0 }));
    //     ExprId(id as Id)
    // }

    // pub fn add_stmt(&mut self, stmt: Stmt) -> StmtId {
    //     let id = self.stmts.len();
    //     self.stmts.push((stmt, Span { start: 0, end: 0 }));
    //     StmtId(id as Id)
    // }

    // pub fn add_ident(&mut self, s: &str) -> IdentId {
    //     IdentId(self.idents.add(s))
    // }

    // pub fn add_ty_annot(&mut self, ty: TyAnnot) -> TyAnnotId {
    //     let id = self.annots.len();
    //     self.annots.push((ty, Span { start: 0, end: 0 }));
    //     TyAnnotId(id as Id)
    // }
}

pub struct TypedAst {
    pub tree: Ast,
    pub types: Interner<Type>,
    pub funcs_instances: HashMap<TypeId, FuncInfo>,
    pub structs_instances: HashMap<TypeId, StructInfo>,
    pub expr_types: HashMap<ExprId, TypeId>,
}
impl TypedAst {
    pub fn new(tree: Ast, tc: Typechecker) -> Self {
        Self {
            tree,
            types: tc.types,
            funcs_instances: tc.funcs_instances,
            structs_instances: tc.structs_instances,
            expr_types: tc.expr_types,
        }
    }

    pub fn get_type(&self, ty: TypeId) -> &Type {
        self.types.get(ty.0)
    }

    pub fn get_expr_type(&self, expr: ExprId) -> &Type {
        let ty_id = self.get_expr_type_id(expr);
        self.get_type(ty_id)
    }

    pub fn get_expr_type_id(&self, expr: ExprId) -> TypeId {
        // we can be safe to call unwrap here, because we assume all expressions have been mapped to a type
        self.expr_types.get(&expr).unwrap().to_owned()
    }
}
