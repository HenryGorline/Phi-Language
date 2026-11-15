use mem::phic_mem_block::PhiCMemBlock;
use mem::phic_mem_layout::PhiCMemLayout;
use phic::core::ast::phic_block::PhiCBlock;
use phic::core::ast::phic_expr::{PhiCCallableExpr, PhiCExpr, PhiCLiteralExpr, PhiCQualifierExpr, PhiCUnaryExpr};
use phic::core::ast::phic_expr::PhiCUnaryExpr::Not;
use phic::core::ast::phic_parameter::PhiCParameter;
use phic::core::ast::phic_stmt::PhiCStmt;
use phic::core::function::phic_context::PhiCContext;
use phic::core::function::phic_function::PhiCFunction;
use phic::core::namespace::phic_namespace::PhiCNamespaceMember;
use phic::core::phic_compiler::PhiCCompiler;
use phic::core::phic_runtime::initialize_phi_module;
use phic::core::value::phic_type::PhiCType;
use crate::mem::phic_mem_handle::PhiCHandleType;
use crate::mem::phic_mem_heap::PhiCMemHeap;

pub mod mem;


pub fn main() {
    let mut compiler = PhiCCompiler::new();
    let output = compiler.compile("Main",vec![
        PhiCNamespaceMember::Function(PhiCFunction::new(
            "Swap",
            vec![
                PhiCParameter::new("x",PhiCType::Ref(Box::new(PhiCType::Int32)),true,None),
                PhiCParameter::new("y",PhiCType::Ref(Box::new(PhiCType::Int32)),true,None),
            ],
            Some(PhiCType::Int32),
            PhiCBlock::new(
                vec![
                    PhiCStmt::Var("temp",PhiCExpr::Qualifier(PhiCQualifierExpr::Dereference("x"))),
                    PhiCStmt::RefAssign("x",PhiCExpr::Qualifier(PhiCQualifierExpr::Dereference("y"))),
                    PhiCStmt::RefAssign("y",PhiCExpr::Qualifier(PhiCQualifierExpr::Variable("temp"))),
                    PhiCStmt::Return(Some(PhiCExpr::Literal(PhiCLiteralExpr::Int32(0))))
                ]
            )
        )),
        PhiCNamespaceMember::Function(PhiCFunction::new(
            "Main",
            vec![],
            Some(PhiCType::Int32),
            PhiCBlock::new(
                vec![
                    PhiCStmt::Var("x",PhiCExpr::Literal(PhiCLiteralExpr::Int32(5))),
                    PhiCStmt::Var("y",PhiCExpr::Literal(PhiCLiteralExpr::Int32(6))),

                    PhiCStmt::Var("call", PhiCExpr::Callable(PhiCCallableExpr::Call("Swap",vec![
                        PhiCExpr::Qualifier(PhiCQualifierExpr::Reference("x")),
                        PhiCExpr::Qualifier(PhiCQualifierExpr::Reference("y")),
                    ]))),

                    PhiCStmt::Return(Some(PhiCExpr::Qualifier(PhiCQualifierExpr::Variable("y")))),


                ]
            )
        ))
    ]).unwrap();
    let func_id = output.get_entry_point();
    let func : fn() -> i64 = unsafe { std::mem::transmute(func_id) };
    println!("{}",func());


}
