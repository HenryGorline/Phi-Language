#[derive(Clone,Copy,Debug,PartialEq)]
pub enum PhiCType{
    Bool,
    Char,
    Float32,
    Float64,
    Int8,
    Int16,
    Int32,
    Int64
}
impl PhiCType{
    pub fn size(&self) -> u32 {
        match self {
            PhiCType::Bool => 1,
            PhiCType::Char => 1,
            PhiCType::Float32 => 4,
            PhiCType::Float64 => 8,
            PhiCType::Int8 => 1,
            PhiCType::Int16 => 2,
            PhiCType::Int32 => 4,
            PhiCType::Int64 => 8
        }
    }
    pub fn to_string(&self) -> String {
        match self {
            PhiCType::Bool => String::from("bool"),
            PhiCType::Char => String::from("char"),
            PhiCType::Float32 => String::from("float32"),
            PhiCType::Float64 => String::from("float64"),
            PhiCType::Int8 => String::from("int8"),
            PhiCType::Int16 => String::from("int16"),
            PhiCType::Int32 => String::from("int32"),
            PhiCType::Int64 => String::from("int64")
        }
    }
}