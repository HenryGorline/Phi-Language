use indexmap::IndexMap;
use phic::core::ast::phic_block::PhiCBlock;
use phic::core::ast::phic_expr::{PhiCCallableExpr, PhiCExpr, PhiCLiteralExpr, PhiCMatchCase, PhiCMatchExpr, PhiCObjectExpr, PhiCQualifierExpr};
use phic::core::ast::phic_stmt::PhiCStmt;
use phic::core::function::phic_function::PhiCFunction;
use phic::core::function::phic_method::PhiCMethod;
use phic::core::namespace::phic_module::PhiCNamespaceMember;
use phic::core::phic_compiler::PhiCCompiler;
use phic::core::value::object::phic_class::PhiCClass;
use phic::core::value::object::phic_enum::PhiCEnum;
use phic::core::value::phic_type::PhiCType;

pub mod mem;
pub mod grammar;
pub fn main() {
    let mut compiler = PhiCCompiler::new();
    let output = compiler.compile("Main", vec![
        PhiCNamespaceMember::Class(PhiCClass::new(
            "Vec3",
            IndexMap::from([
                ("x", PhiCType::Int32),
                ("y", PhiCType::Int32),
                ("z", PhiCType::Int32),
            ])
        )),
        PhiCNamespaceMember::Method(PhiCMethod::new(
            "Vec3",
            "GetZ",
            vec![],
            Some(PhiCType::Int32),
            PhiCBlock::new(vec![
                PhiCStmt::Return(Some(
                    PhiCExpr::Qualifier(PhiCQualifierExpr::Property(
                        Box::new(PhiCExpr::Qualifier(PhiCQualifierExpr::Variable("this"))),
                        "z"
                    ))
                ))
            ])
        )),
        PhiCNamespaceMember::Function(PhiCFunction::new(
            "Main",
            vec![],
            Some(PhiCType::Int32),
            PhiCBlock::new(
                vec![
                    PhiCStmt::Var("vec3",PhiCExpr::Object(PhiCObjectExpr::Class("Vec3",vec![
                        PhiCExpr::Literal(PhiCLiteralExpr::Int32(10)),
                        PhiCExpr::Literal(PhiCLiteralExpr::Int32(20)),
                        PhiCExpr::Literal(PhiCLiteralExpr::Int32(30)),
                    ]))),
                    PhiCStmt::Return(Some(PhiCExpr::Callable(PhiCCallableExpr::Method(
                        Box::new(PhiCExpr::Qualifier(PhiCQualifierExpr::Variable("vec3"))),
                        "GetZ",
                        vec![]
                    ))))

                ]
            )
        ))
    ]).unwrap();
    let func_id = output.get_entry_point();
    let func : fn() -> i8 = unsafe { std::mem::transmute(func_id) };
    println!("{}",func());
}