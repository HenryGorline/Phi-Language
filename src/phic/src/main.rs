use indexmap::IndexMap;
use phic::core::ast::phic_block::PhiCBlock;
use phic::core::ast::phic_expr::{PhiCExpr, PhiCLiteralExpr, PhiCObjectExpr, PhiCQualifierExpr};
use phic::core::ast::phic_stmt::PhiCStmt;
use phic::core::function::phic_function::PhiCFunction;
use phic::core::namespace::phic_namespace::PhiCNamespaceMember;
use phic::core::phic_compiler::PhiCCompiler;
use phic::core::value::object::phic_class::{PhiCClass, PhiCProperty};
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
            Some(PhiCType::Int32),
            PhiCBlock::new(
                vec![
                    PhiCStmt::Var("vec2",PhiCExpr::Object(PhiCObjectExpr::Instance("Vector2",vec![
                        PhiCExpr::Literal(PhiCLiteralExpr::Int32(4)),
                        PhiCExpr::Literal(PhiCLiteralExpr::Int32(5))
                    ]))),
                    PhiCStmt::PropertyAssign("vec2","y",PhiCExpr::Literal(PhiCLiteralExpr::Int32(6))),
                    PhiCStmt::Return(Some(PhiCExpr::Qualifier(PhiCQualifierExpr::Property("vec2","y"))))
                ]
            )
        ))
    ]).unwrap();
    let func_id = output.get_entry_point();
    let func : fn() -> i64 = unsafe { std::mem::transmute(func_id) };
    println!("{}",func());


}
