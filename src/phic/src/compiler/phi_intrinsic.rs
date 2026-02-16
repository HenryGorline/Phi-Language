use crate::types::phi_type::PhiType;

#[derive(Clone,Debug)]
pub struct PhiIntrinsic{
    pub name: String,
    pub parameters: Vec<PhiType>,
    pub return_type: PhiType,
    pub ptr: *const u8
}
impl PhiIntrinsic {
    pub fn new(name:String,parameters: Vec<PhiType>, return_type: PhiType, ptr: *const u8) -> PhiIntrinsic {
        PhiIntrinsic{name,parameters, return_type, ptr}
    }

}