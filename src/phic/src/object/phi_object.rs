use indexmap::IndexMap;
use crate::compiler::phi_compiler::PhiCompiler;
use crate::expr::phi_expr::PhiExpr;
use crate::object::phi_impl::PhiImpl;
use crate::sym::phi_parameter::PhiParameter;
use crate::types::phi_type::PhiType;

#[derive(Clone, Debug, PartialEq)]
pub struct PhiObject {
    pub properties: Vec<PhiParameter>,
    pub parent: Option<(String,Vec<PhiExpr>)>,
    pub implementation: PhiImpl,
}
impl PhiObject {
    pub fn new(properties:Vec<PhiParameter>,parent: Option<(String,Vec<PhiExpr>)>,implementation:PhiImpl) -> PhiObject {
        PhiObject {
            properties,
            parent,
            implementation
        }
    }
}