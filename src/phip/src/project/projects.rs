
use std::io::Write;
use std::path::PathBuf;
use std::time::Instant;
use phic::colorized::{colorize_println, Colors};
use phic::compiler::phi_compiler::PhiCompiler;
use phic::compiler::phi_module::{PhiDecl};
use phic::error::phi_error::{PhiError, PhiErrorType};
use walkdir::WalkDir;
use crate::project::project::PhiProject;

pub fn print_log(input:&str){
    colorize_println(input,Colors::BrightBlackFg);
}
pub fn print_err(input:&str){
    colorize_println(input,Colors::RedFg);
}
pub fn get_project(path:PathBuf) -> PhiProject{
    let project_file = std::fs::read_to_string(path.join("project.phip"));
    if project_file.is_err(){
        colorize_println("Project directory does not contain a project.phip file",Colors::RedFg);
        std::process::exit(1);
    }
    serde_xml_rs::from_str(&project_file.unwrap()).unwrap()
}
pub fn create_project(path:PathBuf,name:String,tracker:bool) -> PhiProject{
    let project_file = std::fs::File::create(path.join("project.phip"));
    if project_file.is_err(){
        colorize_println("Error creating project.phip file",Colors::RedFg);
        std::process::exit(1);
    }
    let project = PhiProject::new(name,tracker);
    project_file.unwrap().write_all(serde_xml_rs::to_string(&project).unwrap().as_bytes()).unwrap();
    project
}
pub fn build_project_standard(path:PathBuf,project: PhiProject) {
    let start = Instant::now();
    colorize_println(&format!("Building project '{}'",project.name),Colors::BrightBlackFg);
    let src_dir = path.join("src");
    let mut compiler = PhiCompiler::new();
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
                colorize_println(&format!("Error reading file: {}", entry.path().to_str().unwrap()), Colors::RedFg);
                return;
            }
            let contents = &contents.unwrap().clone();
            let parsed = parse_file(contents);
            if parsed.is_err() {
                print_err(&format!("Error parsing file: {}", entry.path().to_str().unwrap()));
                return;
            }
            let parsed = parsed.unwrap();
            colorize_println(format!("Building module '{}'",parsed.0),Colors::BrightBlackFg);
            let compile_result = compiler.compile(parsed.0,parsed.1);
            if compile_result.is_err() {
                colorize_println(&format!("Error compiling file: {:?}", compile_result.err().unwrap()), Colors::RedFg);
                return;
            }
            let compile_result = compile_result.unwrap();
            if compile_result.0.functions.contains_key("Main"){
                colorize_println(format!("Executing initializer for module '{}'",compile_result.0.name),Colors::BrightBlackFg);
                let init = compile_result.1.get_finalized_function(compile_result.0.functions.get("Main").unwrap().id.unwrap());
                let main : fn() -> i32 = unsafe { std::mem::transmute(init) };
                let exit_code = main();
                if exit_code != 0 {
                    colorize_println(&format!("Module '{}' exited with non zero value {}. Aborting project build.",compile_result.0.name,exit_code),Colors::RedFg);
                    return;
                }
            }
        }
    }
    colorize_println("Build completed successfully",Colors::BrightBlackFg);
    let end = Instant::now();
    let duration = end.duration_since(start);
    let seconds = duration.as_millis() as f64 / 1000.0;
    if project.tracker {
        colorize_println(&format!("Tracker build time: {} seconds", seconds), Colors::BrightBlackFg);
    }
}
pub fn parse_file(code:&str) -> Result<(String,Vec<PhiDecl>),PhiError>{
    let parse_result = phic::phigrammar::parse_module(code);
    match parse_result {
        Ok((_,module)) => Ok(module),
        Err(e) => Err(PhiError::new(format!("Error parsing module: {:?}",e),PhiErrorType::ParsingError)),
    }
}