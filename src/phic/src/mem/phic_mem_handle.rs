
#[derive(Clone,Copy,Debug,PartialEq)]
pub struct PhiCMemHandle{
    pub ptr: *mut u8,
    pub handle_type: PhiCHandleType
}

#[derive(Clone,Copy,Debug,Default,PartialEq)]
pub enum PhiCHandleType{
    #[default]
    Default,
    Any,
    ReadOnly,
    WriteOnly
}
impl PhiCMemHandle{
    pub fn new(ptr: *mut u8,handle_type: PhiCHandleType) -> PhiCMemHandle {
        PhiCMemHandle{ptr, handle_type }
    }
}