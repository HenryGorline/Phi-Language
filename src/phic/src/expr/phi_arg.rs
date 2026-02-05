use crate::expr::phi_expr::PhiExpr;

#[derive(Clone, Debug, PartialEq)]
pub enum PhiArg{
    Expr(PhiExpr),
    Var(String),
}