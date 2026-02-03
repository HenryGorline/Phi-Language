
use crate::stmt::phi_block::PhiBlock;
use crate::sym::phi_parameter::PhiParameter;
use crate::types::phi_type::PhiType;
use cranelift_module::FuncId;

#[derive(Clone, Debug, PartialEq)]
pub struct PhiFunc {
    pub name: String,

    pub parameters: Vec<PhiParameter>,
    pub return_type: PhiType,
    pub block: PhiBlock,
    pub id: Option<FuncId>,
}
impl PhiFunc {
    pub fn new(
        name: String,
        parameters: Vec<PhiParameter>,
        return_type: PhiType,
        block: PhiBlock,
    ) -> PhiFunc {
        PhiFunc {
            name,
            parameters,
            return_type,
            block,
            id: None,
        }
    }
}