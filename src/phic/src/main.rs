use indexmap::IndexMap;
use phic::core::ast::phic_block::PhiCBlock;
use phic::core::ast::phic_expr::{PhiCBinaryExpr, PhiCExpr, PhiCLiteralExpr, PhiCObjectExpr, PhiCQualifierExpr};
use phic::core::ast::phic_stmt::PhiCStmt;
use phic::core::function::phic_function::PhiCFunction;
use phic::core::namespace::phic_namespace::PhiCNamespaceMember;
use phic::core::phic_compiler::PhiCCompiler;
use phic::core::value::phic_class::{PhiCClass, PhiCProperty};
use phic::core::value::phic_type::PhiCType;

pub mod mem;

pub fn main() {
    let mut compiler = PhiCCompiler::new();
    let output = compiler.compile("Main", vec![
        PhiCNamespaceMember::Class(PhiCClass::new(
            "Vector2",
            IndexMap::from([("x",PhiCProperty::new(PhiCType::Int32)),("y",PhiCProperty::new(PhiCType::Int32))])
        )),
        PhiCNamespaceMember::Function(PhiCFunction::new(
            "Main",
            vec![],
            Some(PhiCType::Object(String::from("Vector2"))),
            PhiCBlock::new(
                vec![
                    PhiCStmt::Var("vec2",PhiCExpr::Object(PhiCObjectExpr::Instance("Vector2",vec![
                        PhiCExpr::Literal(PhiCLiteralExpr::Int32(4)),
                        PhiCExpr::Literal(PhiCLiteralExpr::Int32(5))
                    ]))),
                    PhiCStmt::Return(Some(PhiCExpr::Qualifier(PhiCQualifierExpr::Variable("vec2"))))
                ]
            )
        ))
    ]).unwrap();
    let func_id = output.get_entry_point();
    let func : fn() -> i64 = unsafe { std::mem::transmute(func_id) };
    println!("{}",func());


}
