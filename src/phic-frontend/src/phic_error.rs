use phic_ir::vm::phic_vm_error::PhiCVMError;

use crate::ast::phic_ast_error::PhiCASTError;

#[derive(Clone,Debug,PartialEq)]
pub enum PhiCError{
    AST(PhiCASTError),
    VM(PhiCVMError),
}