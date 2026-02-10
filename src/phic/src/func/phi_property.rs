use crate::stmt::phi_block::PhiBlock;
use crate::types::phi_type::PhiType;

#[derive(Clone, Debug)]
pub struct PhiProperty{
    pub type_decl:PhiType,
    pub name:String,
    pub getter:Option<PhiBlock>,
    pub setter:Option<PhiBlock>,
}
impl PhiProperty {
    pub fn new(type_decl:PhiType,name:String, getter:Option<PhiBlock>, setter:Option<PhiBlock>) -> PhiProperty {
        PhiProperty {type_decl,name, getter, setter}
    }
}