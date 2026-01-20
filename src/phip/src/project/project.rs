use serde::{Deserialize, Serialize};

#[derive(Clone,Debug,Deserialize,Serialize)]
pub struct PhiProject{
    pub name: String,
}
impl PhiProject{
    pub fn new(name: String) -> PhiProject{
        PhiProject{
            name,
        }
    }
}