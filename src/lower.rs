use crate::*;

struct ExprAtomId(Id);
struct StmtAtomId(Id);

enum ExprAtom {
    Literal,
    Variable,
    Unary,
    Binary,
    Ternary,
    Grouping,
    Call,
    Indexing,
    Member,
}

enum StmtAtom {
    Expr,
    Block,
    Decl,
    IfElse,
    While,
    Assign,
    Return,
    Break,
    Continue,
}

pub fn lower(ast: TypedAst) -> TypedAst {
    // we need to desugar blocks and if-else statements

    // 1. declare temporary value before block
    // 2. add new statement at end of block, and assign final expression to temporary value
    // 3. block should be substituted with this value

}
