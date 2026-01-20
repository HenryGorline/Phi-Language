use std::fs::File;
use std::io::Write;
use std::path::PathBuf;
use std::process::Command;
use phic::colorized::{colorize_println, Colors};
use phic::compiler::compiler::PhiCompiler;
use phic::compiler::phi_module::PhiModule;
use phic::error::phi_error::{PhiError, PhiErrorType};
use serde::de::Unexpected::Str;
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
pub fn create_project(path:PathBuf,name:String){
    let project_file = std::fs::File::create(path.join("project.phip"));
    if project_file.is_err(){
        colorize_println("Error creating project.phip file",Colors::RedFg);
        std::process::exit(1);
    }
    let project = PhiProject::new(name);
    project_file.unwrap().write_all(serde_xml_rs::to_string(&project).unwrap().as_bytes()).unwrap();
}
pub fn build_project_standard(path:PathBuf,project: PhiProject) {
    let src_dir = path.join("src");
    let bin_dir = path.join("bin");
    let bin_src_dir = bin_dir.join("src");
    std::fs::create_dir_all(bin_src_dir.clone()).unwrap();
    let mut compiler = PhiCompiler::new();

    for path in WalkDir::new(src_dir) {
        let entry = match path {
            Ok(entry) => entry,
            Err(e) => {
                print_err(&format!("Error reading directory entry: {}", e));
                return;
            }
        };
        if entry.file_type().is_file() {
            let contents = std::fs::read_to_string(entry.path());
            if contents.is_err() {
                colorize_println(&format!("Error reading file: {}", entry.path().to_str().unwrap()), Colors::RedFg);
                return;
            }
            let parsed = parse_file(&contents.unwrap());
            if parsed.is_err() {
                print_err(&format!("Error parsing file: {}", entry.path().to_str().unwrap()));
                return;
            }
            let parsed = parsed.unwrap();
            let compile_result = compiler.compile(parsed.clone());
            if compile_result.is_err() {
                colorize_println(&format!("Error compiling file: {:?}", compile_result.err().unwrap()), Colors::RedFg);
                return;
            }
            let compile_result = compile_result.unwrap();
            let object_path = bin_src_dir.join(entry.path().file_name().unwrap()).with_extension("o");
            let object_file = File::create(object_path.clone());
            if object_file.is_err(){
                colorize_println(&format!("Error creating object file: {:?}", object_path), Colors::RedFg);
                return;
            }
            object_file.unwrap().write_all(compile_result.object.write().unwrap().as_slice()).unwrap();
        }
    }
}
pub fn execute_project(path:PathBuf,project: PhiProject){
    let src_dir = path.join("src");
    let bin_dir = path.join("bin");
    let bin_src_dir = bin_dir.join("src");

    let mut files = Vec::new();


    let lib_path = bin_dir.join("phiclib.lib");
    files.push(lib_path.to_str().unwrap().to_string());
    for path in WalkDir::new(bin_src_dir){
        let entry = match path {
            Ok(entry) => entry,
            Err(e) => {
                print_err(&format!("Error reading directory entry: {}", e));
                return;
            }
        };
        if entry.file_type().is_file(){
            files.push(entry.path().to_str().unwrap().to_string());
        }
    }
    let mut linker = Command::new("clang++");

    // Add input files
    for file in files {
        linker.arg(file);
    }
    
    // Add the library
    linker.arg(lib_path.to_str().unwrap());
    
    linker.arg("-lws2_32");
    linker.arg("-lntdll");
    linker.arg("-luserenv");
    
    // Set output path
    let output_path = bin_dir.join(&format!("{}.exe", project.name));
    linker.arg("-o");
    linker.arg(output_path.to_str().unwrap());
    println!("Linker command: {:?}", linker);
    let output = linker.output().unwrap();

    if !linker.status().unwrap().success(){
        let error = String::from_utf8_lossy(&output.stderr);
        colorize_println(&format!("Error linking object files: {:?}", error), Colors::RedFg);
        return;
    }
    let mut command = Command::new(output_path.to_str().unwrap().to_string());
    let command_output = command.output().unwrap();
    if !command.status().unwrap().success(){
        let error = String::from_utf8_lossy(&command_output.stderr);
        colorize_println(&format!("Execution error: {:?}", error), Colors::RedFg);
        return;
    }
}
pub fn parse_file(code:&str) -> Result<PhiModule,PhiError>{
    let parse_result = phic::phigrammar::parse_module(code);
    match parse_result {
        Ok((_,module)) => Ok(module),
        Err(e) => Err(PhiError::new(format!("Error parsing module: {:?}",e),PhiErrorType::ParsingError)),
    }
}