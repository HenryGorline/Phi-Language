use crate::ast::phic_func::PhiCFunc;


#[derive(Clone, Debug, PartialEq)]
pub struct PhiCModuleNode<'a> {
    pub name: &'a str,
    pub members: Vec<PhiCMember<'a>>,
}
#[derive(Clone, Debug, PartialEq)]
pub enum PhiCMember<'a> {
    Function(PhiCFunc<'a>),
}
impl <'a>PhiCModuleNode<'a> {
    pub fn new(name: &'a str,members: Vec<PhiCMember<'a>>) -> Self {
        Self {
            name,
            members
        }
    }
}