
#[derive(Clone,Copy,Debug,PartialEq)]
pub enum PhiCInstruction{
    LoadBool(bool),
    LoadChar(char),
    LoadFloat32(f32),
    LoadFloat64(f64),
    LoadInt8(i64),
    LoadInt16(i64),
    LoadInt32(i64),
    LoadInt64(i64),

    Drop,
    Ret,
}
