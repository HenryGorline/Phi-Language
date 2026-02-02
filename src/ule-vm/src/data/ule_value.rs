use crate::data::ule_type::UleType;

pub trait UleValue<Type,Value>{
    fn get_type(&self)->Box<dyn UleType<Type>>;
    fn get_value(&self) -> Value;

}