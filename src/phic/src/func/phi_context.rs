use crate::sym::phi_symbol_table::PhiSymbolTable;
use crate::types::phi_type::PhiType;
#[derive(Clone, Debug)]
pub struct PhiFuncContext{
    pub context_type: PhiContextType,
    pub return_type: PhiType,
    pub symbols:PhiSymbolTable
}
impl PhiFuncContext{
    pub fn new(context_type: PhiContextType,return_type:PhiType,symbols: PhiSymbolTable) -> PhiFuncContext {
        PhiFuncContext{
            context_type,
            return_type,
            symbols
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub enum PhiContextType{
    Global,
    Impl
}