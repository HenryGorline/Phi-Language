use crate::data::ule_type::UleType;
use crate::data::ule_value::UleValue;
pub enum UleInstruction<Type,Value> {
    Nop,
    Stop,
    
    Load(Box<dyn UleValue<Type,Value>>),
    Pop,
    Return
}