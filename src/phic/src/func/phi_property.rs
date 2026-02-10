use crate::stmt::phi_block::PhiBlock;
use crate::types::phi_type::PhiType;

#[derive(Clone, Debug)]
pub struct PhiProperty{
    pub target:String,
    pub name:String,
    pub getter:Option<PhiBlock>,
    pub setter:Option<PhiBlock>,
}
impl PhiProperty {
    pub fn new(target:String,name:String, getter:Option<PhiBlock>, setter:Option<PhiBlock>) -> PhiProperty {
        PhiProperty {target,name, getter, setter}
    }
}