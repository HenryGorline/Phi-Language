use indexmap::IndexMap;
use phic::core::ast::phic_block::PhiCBlock;
use phic::core::ast::phic_expr::{PhiCExpr, PhiCLiteralExpr, PhiCMatchCase, PhiCMatchExpr, PhiCObjectExpr, PhiCQualifierExpr};
use phic::core::ast::phic_stmt::PhiCStmt;
use phic::core::function::phic_function::PhiCFunction;
use phic::core::namespace::phic_namespace::PhiCNamespaceMember;
use phic::core::phic_compiler::PhiCCompiler;
use phic::core::value::object::phic_class::PhiCClass;
use phic::core::value::object::phic_field::PhiCField;
use phic::core::value::phic_type::PhiCType;

pub mod mem;

pub fn main() {
    let mut compiler = PhiCCompiler::new();
    let output = compiler.compile("Main", vec![
        PhiCNamespaceMember::Class(PhiCClass::new(
            "Transform",
            IndexMap::from([
                ("position", PhiCType::Class("Vec3")),
                ("rotation", PhiCType::Class("Vec3")),
            ])
        )),
        PhiCNamespaceMember::Class(PhiCClass::new(
            "Vec3",
            IndexMap::from([
                ("x", PhiCType::Int32),
                ("y", PhiCType::Int32),
                ("z", PhiCType::Int32),
            ])
        )),
        PhiCNamespaceMember::Function(PhiCFunction::new(
            "Main",
            vec![],
            Some(PhiCType::Int32),
            PhiCBlock::new(
                vec![
                    PhiCStmt::Var("transform",PhiCExpr::Object(PhiCObjectExpr::Class("Transform",vec![
                        PhiCExpr::Object(PhiCObjectExpr::Class("Vec3",vec![
                            PhiCExpr::Literal(PhiCLiteralExpr::Int32(0)),
                            PhiCExpr::Literal(PhiCLiteralExpr::Int32(0)),
                            PhiCExpr::Literal(PhiCLiteralExpr::Int32(10))
                        ])),
                        PhiCExpr::Object(PhiCObjectExpr::Class("Vec3",vec![
                            PhiCExpr::Literal(PhiCLiteralExpr::Int32(0)),
                            PhiCExpr::Literal(PhiCLiteralExpr::Int32(45)),
                            PhiCExpr::Literal(PhiCLiteralExpr::Int32(0))
                        ]))
                    ]))),
                    PhiCStmt::Return(Some(PhiCExpr::Qualifier(PhiCQualifierExpr::Property(
                        Box::new(PhiCExpr::Qualifier(PhiCQualifierExpr::Property(Box::new(PhiCExpr::Qualifier(PhiCQualifierExpr::Variable("position")),"rotation"))),
                                                    Box::new(PhiCExpr::Qualifier(PhiCQualifierExpr::Property(Box::new(PhiCExpr::Qualifier(PhiCQualifierExpr::Variable("position")),"rotation"))),
                    ))))
                ]
            )
        ))
    ]).unwrap();
    let func_id = output.get_entry_point();
    let func : fn() -> i8 = unsafe { std::mem::transmute(func_id) };
    println!("{}",func());


}
