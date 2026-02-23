use cranelift::prelude::{Type, types::I64};

#[derive(Clone,Debug,PartialEq)]
pub enum PhiCTypeLayout {
    Value(Type),
    Ref,
}
impl PhiCTypeLayout{
    pub fn raw(&self) -> Type{
        match self {
            PhiCTypeLayout::Value(t) => t.clone(),
            PhiCTypeLayout::Ref => I64
        }
    }
    pub fn size(&self) -> u32{
        match self {
            PhiCTypeLayout::Value(t) => t.bytes(),
            PhiCTypeLayout::Ref => 8
        }
    }
}