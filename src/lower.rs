use crate::*;

struct NodeId(Id);

struct Sym {
    original: Option<IdentId>,
    id: Id,
}

enum IRExpr {
    Empty,
    IntLiteral(u32),
    FloatLiteral(f32),
    BoolLiteral(bool),

    Variable(Sym),
    Assign { lhs: NodeId, rhs: NodeId },
    Grouping(NodeId),

    Unary(NodeId),
    Binary { lhs: NodeId, rhs: NodeId },
    Ternary { cond: NodeId, first: NodeId, second: NodeId },

    Call { callee: NodeId, args: List<NodeId>, },

    Expr(NodeId),
    Return(NodeId),

    Break,
    Continue,
    VarDecl { ty: TypeId, sym: Sym, rhs: Option<NodeId> },
}

enum IRStmt {
    Block { code: List<NodeId> },
    FuncDecl { name: Sym, params: List<(Sym, TypeId)>, ret: TypeId, code: List<NodeId> },
    StructDecl { name: Sym, fields: List<(Sym, TypeId)> },
}

#[derive(Default)]
struct Lower {
    counter: Id,
    exprs: Vec<IRExpr>,
    stmts: Vec<IRStmt>,
}

impl Lower {
    fn add_expr(&mut self, node: IRExpr) -> NodeId {
        let id = self.exprs.len();
        self.exprs.push(node);
        NodeId(id as Id)
    }

    fn add_stmt(&mut self, node: IRStmt) {
        self.stmts.push(node);
    }

    fn id(&mut self) -> Id {
        self.counter += 1;
        self.counter - 1
    }

    fn lower_expr(&mut self, id: ExprId, ast: &TypedAst) -> NodeId {
        let expr = ast.tree.get_expr(id);
        let node = match expr {
            Expr::Empty => IRExpr::Empty,
            Expr::IntLiteral(x) => IRExpr::IntLiteral(*x),
            Expr::FloatLiteral(x) => IRExpr::FloatLiteral(*x),
            Expr::BoolLiteral(x) => IRExpr::BoolLiteral(*x),
            Expr::StructLiteral(ident_id, items) => todo!(),
            Expr::Variable(ident_id) => IRExpr::Variable(Sym { original: Some(*ident_id), id: self.id() }),
            Expr::Assign { lhs, rhs } => IRExpr::Assign { lhs: self.lower_expr(*lhs, ast), rhs: self.lower_expr(*rhs, ast) },
            Expr::Grouping(expr_id) => IRExpr::Grouping(self.lower_expr(*expr_id, ast)),
            Expr::Unary { op, rhs } => IRExpr::Unary(self.lower_expr(*rhs, ast)),
            Expr::Binary { op, lhs, rhs } => IRExpr::Binary { lhs: self.lower_expr(*lhs, ast), rhs: self.lower_expr(*rhs, ast) },
            Expr::Ternary { cond, first, second } => IRExpr::Ternary { cond: self.lower_expr(*cond, ast), first: self.lower_expr(*first, ast), second: self.lower_expr(*second, ast) },

            Expr::Call { callee, args } => IRExpr::Call { callee: self.lower_expr(*callee, ast), args: args.iter().map(|a| self.lower_expr(*a, ast)).collect() },
            Expr::Indexing { src, idx } => todo!(),
            Expr::Member { src, member } => todo!(),

            Expr::Block(block) => {
                if let Some(ret) = block.ret {
                    let ret_ty = ast.get_expr_type_id(ret);
                    self.add_expr(IRExpr::VarDecl { ty: ret_ty, sym: Sym { original: None, id: self.id() }, rhs: None });
                }

                let mut list = Vec::new();
                self.add_stmt(IRStmt::Block(list.into()));

                IRExpr::Variable(())
            },

            Expr::IfElse { cond, first, second } => todo!(),
            Expr::While { cond, code } => todo!(),
        };

        self.add_expr(node)
    }

    fn lower_stmt(&mut self, id: StmtId, ast: &TypedAst) -> NodeId {

    }
}

pub fn lower(ast: &TypedAst) -> Lower {
    let mut low = Lower::default();


}


// #[derive(Default)]
// struct Lower {
//     // whenever we desugar a block, it should be placed back into the statements stack, before the 'expression statement' appears.
//     pending_blocks: VecDeque<ExprId>,
//     counter: usize,
// }
// impl Lower {
//     pub fn lower_expr(&mut self, id: ExprId, ast: &Ast) -> ExprId {
//         let expr = ast.get_expr(id);
//         let res = match expr {
//             Expr::Empty |
//             Expr::IntLiteral(_) |
//             Expr::FloatLiteral(_) |
//             Expr::BoolLiteral(_) |
//             Expr::Variable(_) => expr.clone(),

//             Expr::Assign { lhs, rhs } => Expr::Assign { lhs: self.lower_expr(*lhs, ast), rhs: self.lower_expr(*rhs, ast) },

//             Expr::StructLiteral(ident_id, items) => Expr::StructLiteral(*ident_id, items.iter().map(|item| (item.0, self.lower_expr(item.1, ast))).collect()),
//             Expr::Grouping(expr_id) => Expr::Grouping(self.lower_expr(*expr_id, ast)),
//             Expr::Unary { op, rhs } => Expr::Unary { op: *op, rhs: self.lower_expr(*rhs, ast) },
//             Expr::Binary { op, lhs, rhs } => Expr::Binary { op: *op, lhs: self.lower_expr(*lhs, ast), rhs: self.lower_expr(*rhs, ast) },
//             Expr::Ternary { cond, first, second } => Expr::Ternary { cond: *cond, first: self.lower_expr(*first, ast), second: self.lower_expr(*second, ast) },

//             Expr::Call { callee, args } => Expr::Call { callee: self.lower_expr(*callee, ast), args: args.iter().map(|arg| self.lower_expr(*arg, ast)).collect() },
//             Expr::Indexing { src, idx } => Expr::Indexing { src: self.lower_expr(*src, ast), idx: self.lower_expr(*idx, ast) },
//             Expr::Member { src, member } => Expr::Member { src: self.lower_expr(*src, ast), member: *member },

//             Expr::IfElse { cond, first, second } => {
//                 // if this returns a value, desugar to ternary operator
//                 // otherwise, it is a simple if else block

//                 // TODO: this wont work, gotos are required

//                 Expr::IfElse { cond: self.lower_expr(*cond, ast), first: self.lower_expr(*first, ast), second: second.map(|x| self.lower_expr(x, ast)) }
//             }
//             Expr::While { cond, code } => Expr::While { cond: self.lower_expr(*cond, ast), code: self.lower_expr(*code, ast) },

//             Expr::Block(block) => self.lower_block(block, ast),
//         };

//         self.ast.add_expr(res)
//     }

//     pub fn lower_block(&mut self, block: &Block, ast: &Ast) -> Expr {
//         let mut list = Vec::new();

//         let last = if let Some(ret) = block.ret {
//             // this block has a return type
//             // 1. add a new tmp variable, with the same type as the return value
//             // 2. assign the last expression to this variable
//             // 3. add a variable access expression to the tmp

//             // TODO: not sure about this, we are doing unnecessary work creating allocating a string for a fake ident. Should take a free id from interner
//             let tmp_ident = format!("tmp_{}", self.counter);
//             self.counter += 1;
//             let ident_id = self.ast.add_ident(&tmp_ident);

//             let tmp = Stmt::VarDecl(VarContent { name: ident_id, ty: None, rhs: None });
//             self.ast.add_stmt(tmp);

//             for id in block.iter_skip_last().copied() {
//                 while let Some(block) = self.pending_blocks.pop_front() {
//                     list.push(self.ast.add_stmt(Stmt::Expr(block)));
//                 }

//                 list.push(self.lower_stmt(id, ast));
//             }
//             while let Some(block) = self.pending_blocks.pop_front() {
//                 list.push(self.ast.add_stmt(Stmt::Expr(block)));
//             }

//             let last = Expr::Assign { lhs: self.ast.add_expr(Expr::Variable(ident_id)), rhs: self.lower_expr(ret, ast) };
//             let assign_expr = self.ast.add_expr(last);
//             list.push(self.ast.add_stmt(Stmt::Expr(assign_expr)));

//             Expr::Variable(ident_id)
//         } else {
//             // this block doesn't have a return type
//             // simply return an empty expression

//             for id in block.iter().copied() {
//                 while let Some(block) = self.pending_blocks.pop_front() {
//                     list.push(self.ast.add_stmt(Stmt::Expr(block)));
//                 }

//                 list.push(self.lower_stmt(id, ast));
//             }
//             while let Some(block) = self.pending_blocks.pop_front() {
//                 list.push(self.ast.add_stmt(Stmt::Expr(block)));
//             }

//             Expr::Empty
//         };

//         let new_block = Block { list: list.into(), ret: None };
//         let block_expr = self.ast.add_expr(Expr::Block(new_block));
//         self.pending_blocks.push_back(block_expr);

//         last
//     }

//     pub fn lower_stmt(&mut self, id: StmtId, ast: &Ast) -> StmtId {
//         let stmt = ast.get_stmt(id);
//         let res = match stmt {
//             Stmt::VarDecl(var) => {
//                 let rhs = if let Some(expr) = var.rhs {
//                     Some(self.lower_expr(expr, ast))
//                 } else {
//                     None
//                 };

//                 Stmt::VarDecl(VarContent { rhs, ..var.clone() })
//             },
//             Stmt::FuncDecl(func_content) => {
//                 let mut list = Vec::new();

//                 for stmt in func_content.code.iter().copied() {
//                     list.push(self.lower_stmt(stmt, ast));
//                 }

//                 Stmt::FuncDecl(FuncContent { code: Block { list: list.into(), ret: func_content.code.ret.map(|x| self.lower_expr(x, ast)) }, ..func_content.clone() })
//             },

//             Stmt::Expr(expr_id) => Stmt::Expr(self.lower_expr(*expr_id, ast)),
//             Stmt::Return(expr_id) => Stmt::Return(self.lower_expr(*expr_id, ast)),

//             Stmt::StructDecl(_) | Stmt::Break | Stmt::Continue => stmt.clone(),
//         };

//         self.ast.add_stmt(res)
//     }
// }

// pub fn desugar(ast: Ast) -> Ast {
//     let mut lower = Lower::default();

//     for id in &ast.global_stmts {
//         let stmt = lower.lower_stmt(*id, &ast);
//         lower.ast.global_stmts.push(stmt);
//     }

//     lower.ast.idents = ast.idents;
//     lower.ast.annots = ast.annots;

//     lower.ast
// }
