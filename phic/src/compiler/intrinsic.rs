use crate::types::phi_type::PhiType;

#[derive(Clone,Debug)]
pub struct Intrinsic{
    pub parameters: Vec<PhiType>,
    pub return_types: Vec<PhiType>
}
impl Intrinsic {
    pub fn new(parameters: Vec<PhiType>, return_types: Vec<PhiType>) -> Intrinsic {
        Intrinsic{parameters, return_types}
    }

}