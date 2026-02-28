use phic_ir::vm::phic_instruction::PhiCInstruction;
use phic_ir::vm::phic_segment::PhiCSegment;
use crate::ast::phic_ast_error::PhiCASTError;
use crate::ast::phic_stmt::PhiCStmt;

#[derive(Clone,Debug,PartialEq)]
pub struct PhiCBlock<'a>{
    pub statements: Vec<PhiCStmt<'a>>
}
impl<'a> PhiCBlock<'a> {
    pub fn new(statements: Vec<PhiCStmt<'a>>) -> PhiCBlock<'a> {
        PhiCBlock{statements}
    }
    pub fn compile(&self) -> Result<PhiCSegment<'a>,PhiCASTError>{
        let mut segment = PhiCSegment::new(vec![]);
        for stmt in &self.statements {
            stmt.compile(&mut segment)?;
        }
        Ok(segment)
    }
    pub fn is_terminated(&self) -> bool {
        if self.statements.len() == 0 {
            false
        }
        else {
            matches!(self.statements.last().unwrap(),PhiCStmt::Return(_))
        }
    }
}