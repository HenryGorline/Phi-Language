use serde::{Deserialize, Serialize};

#[derive(Clone,Debug,Deserialize,Serialize)]
pub struct PhiProject{
    pub name: String,
    pub tracker: bool,
}
impl PhiProject{
    pub fn new(name: String,tracker:bool) -> PhiProject{
        PhiProject{
            name,
            tracker
        }
    }
}