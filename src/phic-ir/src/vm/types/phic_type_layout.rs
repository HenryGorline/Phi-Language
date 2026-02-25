use cranelift::prelude::{Type, types::I64};

#[derive(Clone,Debug,PartialEq)]
pub enum PhiCIRLayout {
    Value(Type),
    Ref,
}
impl PhiCIRLayout{
    pub fn raw(&self) -> Type{
        match self {
            PhiCIRLayout::Value(t) => t.clone(),
            PhiCIRLayout::Ref => I64
        }
    }
    pub fn size(&self) -> u32{
        match self {
            PhiCIRLayout::Value(t) => t.bytes(),
            PhiCIRLayout::Ref => 8
        }
    }
}