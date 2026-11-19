use indexmap::IndexMap;
use phic::core::ast::phic_block::PhiCBlock;
use phic::core::ast::phic_expr::{PhiCBinaryExpr, PhiCCallableExpr, PhiCExpr, PhiCLiteralExpr, PhiCObjectExpr, PhiCQualifierExpr};
use phic::core::ast::phic_parameter::PhiCParameter;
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
        PhiCNamespaceMember::Function(PhiCFunction::new(
            "Combine",
            vec![
                PhiCParameter::new("x",PhiCType::Int64,false,None),
                PhiCParameter::new("y",PhiCType::Int64,false,None),
            ],
            Some(PhiCType::Int64),
            PhiCBlock::new(
                vec![
                    PhiCStmt::Return(Some(PhiCExpr::Binary(PhiCBinaryExpr::And(
                        Box::new(PhiCExpr::Qualifier(PhiCQualifierExpr::Variable("x"))),
                        Box::new(PhiCExpr::Qualifier(PhiCQualifierExpr::Variable("y"))),
                    ))))
                ]
            )
        )),
        PhiCNamespaceMember::Function(PhiCFunction::new(
            "Apply",
            vec![
                PhiCParameter::new("value",PhiCType::Int32,false,None),
                PhiCParameter::new("func",PhiCType::Func(vec![PhiCType::Int32,PhiCType::Int32],Some(Box::new(PhiCType::Int32))),false,None),
            ],
            Some(PhiCType::Int32),
            PhiCBlock::new(
                vec![
                    PhiCStmt::Return(Some(PhiCExpr::Callable(PhiCCallableExpr::Call(
                        "func",
                        vec![
                            PhiCExpr::Qualifier(PhiCQualifierExpr::Variable("value")),
                            PhiCExpr::Binary(PhiCBinaryExpr::Mul(
                                Box::new(PhiCExpr::Qualifier(PhiCQualifierExpr::Variable("value"))),
                                Box::new(PhiCExpr::Qualifier(PhiCQualifierExpr::Variable("value"))),

                            )),
                        ]
                    ))))
                ]
            )
        )),
        PhiCNamespaceMember::Function(PhiCFunction::new(
            "Main",
            vec![],
            Some(PhiCType::Int32),
            PhiCBlock::new(
                vec![
                    PhiCStmt::Var("combine",PhiCExpr::Qualifier(PhiCQualifierExpr::Function("Combine"))),
                    PhiCStmt::Return(Some(PhiCExpr::Callable(PhiCCallableExpr::Call("Apply",vec![
                        PhiCExpr::Literal(PhiCLiteralExpr::Int32(4)),
                        PhiCExpr::Qualifier(PhiCQualifierExpr::Variable("combine")),

                    ]))))
                ]
            )
        ))
    ]).unwrap();
    let func_id = output.get_entry_point();
    let func : fn() -> i32 = unsafe { std::mem::transmute(func_id) };
    println!("{}",func());


}
