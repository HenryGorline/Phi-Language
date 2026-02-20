use crate::vm::ir::phic_identifier::PhiCIdentifier;

#[derive(Clone, Copy,Debug, PartialEq)]
pub enum PhiCMemType<'a> {
    Stack,
    Slot(PhiCIdentifier<'a>)
}
