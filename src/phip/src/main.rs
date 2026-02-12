use std::path::{Path, PathBuf};
use std::str::FromStr;
use crate::project::project::ProjectType;
use crate::project::projects::{build_project, create_project};

pub mod project;

fn main() {
    let path = PathBuf::from_str("test").unwrap();
    let project = create_project(path.clone(),"Test".to_string(),Some(ProjectType::Executable));
    build_project(path.clone(),project.clone());
}
