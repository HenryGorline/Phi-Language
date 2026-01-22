use std::path::{Path, PathBuf};
use std::str::FromStr;
use phic::types::phi_type::PhiType::Str;
use crate::project::projects::{build_project_standard, create_project, get_project};

pub mod project;

fn main() {
    create_project(PathBuf::from_str("test/").unwrap(),String::from("Test"));
    build_project_standard(PathBuf::from_str("test/").unwrap(), get_project(PathBuf::from_str("test/").unwrap()));
}
