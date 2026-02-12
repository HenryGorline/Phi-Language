use std::fmt::format;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Instant;
use phic::colorized::{colorize_println, Colors};
use phic::compiler::phi_compiler::PhiCompiler;
use phic::compiler::phi_module::{PhiDecl};
use phic::error::phi_error::{PhiError, PhiErrorType};
use walkdir::WalkDir;
use crate::project::project::{PhiProject, ProjectType};

pub fn print_log(input:&str){
    colorize_println(input,Colors::BrightBlackFg);
}
pub fn print_err(input:&str){
    colorize_println(input,Colors::RedFg);
}
pub fn get_project(path:PathBuf) -> PhiProject{
    let project_file = std::fs::read_to_string(path.join("project.phip"));
    if project_file.is_err(){
        print_err("Project directory does not contain a project.phip file");
        std::process::exit(1);
    }
    toml::from_str(&project_file.unwrap()).unwrap()
}
pub fn create_project(path:PathBuf,name:String,project_type: Option<ProjectType>) -> PhiProject{
    let project_file = std::fs::File::create(path.join("project.phip"));
    if project_file.is_err(){
        print_err("Error creating project.phip file");
        std::process::exit(1);
    }
    let project = PhiProject::new(name,project_type.unwrap_or(ProjectType::Executable));
    project_file.unwrap().write_all(toml::to_string(&project).unwrap().as_bytes()).unwrap();
    project
}
pub fn build_project(path:PathBuf,project: PhiProject) {
    let mut compiler = PhiCompiler::new();
    print_log(&format!("Building project '{}'",project.name));
    let src_dir = path.join("src");
    for path in WalkDir::new(src_dir) {
        let entry = match path {
            Ok(entry) => entry,
            Err(e) => {
                print_err(&format!("Error reading directory entry: {}", e));
                return;
            }
        };
        if entry.file_type().is_file() && entry.file_name().to_str().unwrap().ends_with("phi"){
            let contents = std::fs::read_to_string(entry.path());
            if contents.is_err() {
                print_err(&format!("Error reading file: {}", entry.path().to_str().unwrap()));
                return;
            }
            let contents = &contents.unwrap().clone();
            let parsed = parse_file(contents);
            if parsed.is_err() {
                print_err(&format!("Error parsing file: {}", entry.path().to_str().unwrap()));
                return;
            }
            let parsed = parsed.unwrap();
            print_log(&format!("Building module '{}'",parsed.0));
            let compile_result = compiler.compile(parsed.0,parsed.1);
            if compile_result.is_err() {
                print_err(&format!("Error compiling file {}: {:?}", entry.path().to_str().unwrap(),compile_result.err().unwrap()));
                return;
            }
            let compile_result = compile_result.unwrap();
            let main = compiler.get_function(String::from("Main"));
            if main.is_err(){
                print_err(&format!("Error getting main function: {:?}",main.err().unwrap()));
                return;
            }
            let main = compile_result.1.get_finalized_function(main.unwrap().id.unwrap());
            let transmute : fn() -> i32 = unsafe { std::mem::transmute(main) };
            let exit =  transmute();
            print_log(&format!("Module '{}' exited with code {}",project.name,exit))
        }
    }
    print_log("Build completed successfully");
}

pub fn parse_file(code:&str) -> Result<(String,Vec<PhiDecl>),PhiError>{
    let parse_result = phic::phigrammar::parse_module(code);
    match parse_result {
        Ok((_,module)) => Ok(module),
        Err(e) => Err(PhiError::new(format!("Error parsing module: {:?}",e),PhiErrorType::ParsingError)),
    }
}