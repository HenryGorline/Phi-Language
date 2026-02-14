
use crate::stmt::phi_block::PhiBlock;
use crate::sym::phi_parameter::PhiParameter;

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