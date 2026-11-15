use mem::phic_mem_block::PhiCMemBlock;
use mem::phic_mem_layout::PhiCMemLayout;
use phic::core::ast::phic_block::PhiCBlock;
use phic::core::ast::phic_expr::{PhiCArrayExpr, PhiCBinaryExpr, PhiCCallableExpr, PhiCExpr, PhiCLiteralExpr, PhiCQualifierExpr, PhiCUnaryExpr};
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
            "Main",
            vec![],
            Some(PhiCType::Int32),
            PhiCBlock::new(
                vec![
                    PhiCStmt::Var(
                        "array",
                        PhiCExpr::Array(PhiCArrayExpr::Elements(vec![
                            PhiCExpr::Literal(PhiCLiteralExpr::Int32(1)),
                            PhiCExpr::Literal(PhiCLiteralExpr::Int64(3)),
                            PhiCExpr::Literal(PhiCLiteralExpr::Int32(5)),
                            PhiCExpr::Literal(PhiCLiteralExpr::Int32(7)),
                            PhiCExpr::Literal(PhiCLiteralExpr::Int32(5)),
                        ]))
                    ),
                    PhiCStmt::Return(Some(PhiCExpr::Qualifier(PhiCQualifierExpr::Array("array", Box::new(PhiCExpr::Literal(PhiCLiteralExpr::Int32(4)))))))
                ]
            )
        ))
    ]).unwrap();
    let func_id = output.get_entry_point();
    let func : fn() -> i64 = unsafe { std::mem::transmute(func_id) };
    println!("{}",func());


}
