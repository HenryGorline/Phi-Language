use serde::{Deserialize, Serialize};

#[derive(Clone,Debug,Deserialize,Serialize)]
pub struct PhiProject{
    pub name: String,

    pub project_type: ProjectType
}
#[derive(Clone,Debug,PartialEq,Deserialize,Serialize)]
pub enum ProjectType{
    Executable,
    Library
}
impl PhiProject{
    pub fn new(name: String,project_type: ProjectType) -> PhiProject{
        PhiProject{
            name,
            project_type,
        }
    }
}