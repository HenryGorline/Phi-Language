use crate::core::ast::phic_expr::PhiCExpr;
use crate::core::value::phic_type::PhiCType;

#[derive(Clone,Debug,PartialEq)]
pub struct PhiCParameter<'a> {
    pub name: &'a str,
    pub type_decl: PhiCType<'a>,
    pub mutable: bool,
    pub default: Option<PhiCExpr<'a>>
}
impl <'a> PhiCParameter<'a> {
    pub fn new(name: &'a str, type_decl: PhiCType<'a>, mutable : bool,default: Option<PhiCExpr<'a>>) -> PhiCParameter<'a> {
        PhiCParameter { name, type_decl, mutable, default }
    }
}
