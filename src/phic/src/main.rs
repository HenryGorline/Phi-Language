use indexmap::IndexMap;
use phic::core::ast::phic_block::PhiCBlock;
use phic::core::ast::phic_expr::{PhiCCallableExpr, PhiCExpr, PhiCLiteralExpr, PhiCMatchCase, PhiCMatchExpr, PhiCObjectExpr, PhiCQualifierExpr};
use phic::core::ast::phic_stmt::PhiCStmt;
use phic::core::function::phic_function::PhiCFunction;
use phic::core::function::phic_method::PhiCMethod;
use phic::core::phic_compiler::PhiCCompiler;
use phic::core::value::object::phic_class::PhiCClass;
use phic::core::value::object::phic_enum::PhiCEnum;
use phic::core::value::phic_type::PhiCType;

pub mod mem;
pub mod grammar;
pub fn main() {
    let mut compiler = PhiCCompiler::new();
    let output = compiler.compile("Main", vec![

    ]).unwrap();
    let func_id = output.get_entry_point();
    let func : fn() -> i8 = unsafe { std::mem::transmute(func_id) };
    println!("{}",func());
}