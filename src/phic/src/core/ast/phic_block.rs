use crate::core::ast::phic_stmt::PhiCStmt;

#[derive(Clone, Debug, PartialEq)]
pub struct PhiCBlock<'a>{
    pub statements: Vec<PhiCStmt<'a>>
}
impl <'a> PhiCBlock<'a> {
    pub fn new(statements: Vec<PhiCStmt<'a>>) -> PhiCBlock<'a> {
        PhiCBlock{
            statements
        }
    }
    pub fn is_terminated(&self) -> bool{
        match self.statements.last(){
            Some(PhiCStmt::Return(_)) => true,
            _ => false
        }
    }
}