use crate::types::phi_type::PhiType;

#[derive(Clone,Debug)]
pub struct Intrinsic{
    pub name: String,
    pub parameters: Vec<PhiType>,
    pub return_type: PhiType
}
impl Intrinsic {
    pub fn new(name:String,parameters: Vec<PhiType>, return_type: PhiType) -> Intrinsic {
        Intrinsic{name,parameters, return_type}
    }

}