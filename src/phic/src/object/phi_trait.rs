use crate::error::phi_error::PhiError;
use crate::object::phi_impl::PhiImpl;
use crate::types::phi_type::PhiType;

#[derive(Clone, Debug, PartialEq)]
pub struct PhiTrait {
    pub name: String,
    pub implementation: PhiTraitImpl
}
#[derive(Clone, Debug, PartialEq)]
pub enum PhiTraitImpl{
    Types(Vec<PhiType>),
}
impl PhiTrait {
    pub fn new(name: String, implementation: PhiTraitImpl) -> Self {
        Self { name, implementation }
    }
    pub fn is_(&self,type_:PhiType)->Result<(),PhiError>{
        match self.implementation {
            PhiTraitImpl::Types(types) => {
                if types.iter().any(



                    
                )
            }
        }
    }
}