use std::path::{Path, PathBuf};
use std::str::FromStr;
use phic::types::phi_type::PhiType::Str;
use crate::project::projects::{build_project_standard, create_project, get_project};

pub mod project;

fn main() {
    let path = PathBuf::from_str("test").unwrap();
    let project = create_project(path.clone(),"Test".to_string(),true);
    build_project_standard(path,project);
}
