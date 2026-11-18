
use crate::core::value::phic_type::PhiCType;

#[derive(Clone, Debug, PartialEq)]
pub struct PhiCProperty<'a> {
    pub type_decl: PhiCType<'a>
}
impl<'a> PhiCProperty<'a>{
    pub fn new(type_decl:PhiCType<'a>) -> PhiCProperty<'a>{
        PhiCProperty{
            type_decl
        }
    }
}
