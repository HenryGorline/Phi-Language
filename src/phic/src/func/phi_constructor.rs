
use crate::stmt::phi_block::PhiBlock;
use crate::sym::phi_parameter::PhiParameter;
use crate::types::phi_type::PhiType;
use cranelift_module::FuncId;

#[derive(Clone, Debug, PartialEq)]
pub struct PhiConstructor {
    pub parameters: Vec<PhiParameter>,
    pub block: PhiBlock,
}
impl PhiConstructor {
    pub fn new(
        parameters: Vec<PhiParameter>,
        block: PhiBlock,
    ) -> PhiConstructor {
        PhiConstructor {
            parameters,
            block,
        }
    }
}