use std::path::PathBuf;
use std::str::FromStr;
use crate::project::projects::{build_project_standard, create_project, execute_project, get_project};

pub mod project;

fn main() {
    build_project_standard(PathBuf::from_str("test/").unwrap(), get_project(PathBuf::from_str("test/").unwrap()));
    execute_project(PathBuf::from_str("test/").unwrap(), get_project(PathBuf::from_str("test/").unwrap()));
}
