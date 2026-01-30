use crate::types::phi_type::PhiType;
use crate::expr::phi_expr::PhiExpr;

#[derive(Clone,Debug,PartialEq)]
pub struct PhiParameter{
    pub name: String,
    pub type_: PhiType,
    pub default: Option<PhiExpr>,
    pub is_var: bool,
}
impl PhiParameter {
    pub fn new(name: String, type_: PhiType, default: Option<PhiExpr>, is_var: bool) -> PhiParameter {
        PhiParameter { name, type_, default, is_var }
    }
}
