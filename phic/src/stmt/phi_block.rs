use crate::stmt::phi_stmt::PhiStmt;

#[derive(Clone, Debug, PartialEq)]
pub struct PhiBlock {
    pub statements: Vec<PhiStmt>,
}
impl  PhiBlock {
    pub fn new(statements: Vec<PhiStmt>) -> PhiBlock {
        PhiBlock { statements }
    }
    pub fn is_terminated(&self) -> bool {
        match self.statements.last() {
            Some(PhiStmt::Return(_)) => true,
            Some(PhiStmt::Break) => true,
            Some(PhiStmt::Continue) => true,
            _ => false
        }
    }
}