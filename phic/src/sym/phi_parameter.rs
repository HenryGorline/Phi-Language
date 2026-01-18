use crate::types::phi_type::PhiType;
use crate::expr::phi_expr::PhiExpr;

#[derive(Clone,Debug,PartialEq)]
pub struct  PhiParameter{
    pub name: String,
    pub type_: PhiType,
    pub default: Option<PhiExpr>,
}
impl PhiParameter {
    pub fn new(name: String, type_: PhiType, expr: Option<PhiExpr>) -> PhiParameter {
        PhiParameter { name, type_, default: expr }
    }
}