use indexmap::IndexMap;

use crate::{compiler::phi_compiler::PhiCompiler, error::phi_error::PhiError, stmt::phi_stmt::PhiStmt, types::phi_type::PhiType};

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
            _ => false
        }
    }
    pub fn pass_types(&mut self,compiler: &PhiCompiler,type_map: IndexMap<String,PhiType>) -> Result<(), PhiError> {
        for stmt in &mut self.statements {
            stmt.pass_types(compiler, type_map.clone())?;
        }
        Ok(())
    }
}
