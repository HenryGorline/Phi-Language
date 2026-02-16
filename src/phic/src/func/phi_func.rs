use crate::object::phi_component::PhiComponent;
use crate::stmt::phi_block::PhiBlock;
use crate::sym::phi_parameter::PhiParameter;
use crate::types::phi_type::PhiType;
use cranelift_module::FuncId;

#[derive(Clone, Debug, PartialEq)]
pub struct PhiFunc {
    pub name: String,
    pub components: Vec<PhiComponent>,
    pub parameters: Vec<PhiParameter>,
    pub return_type: PhiType,
    pub block: PhiBlock,
    pub func_type: PhiFuncType,
    pub id: Option<FuncId>,
}
impl PhiFunc {
    pub fn new(
        name: String,
        components: Vec<PhiComponent>,
        parameters: Vec<PhiParameter>,
        return_type: PhiType,
        block: PhiBlock,
        func_type: PhiFuncType,
    ) -> PhiFunc {
        PhiFunc {
            name,
            components,
            parameters,
            return_type,
            block,
            func_type,
            id: None,
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub enum PhiFuncType {
    Default,
    Virtual,
    Abstract,
}
