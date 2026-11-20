use indexmap::IndexMap;
use phic::core::ast::phic_block::PhiCBlock;
use phic::core::ast::phic_expr::{PhiCExpr, PhiCLiteralExpr, PhiCMatchCase, PhiCMatchExpr, PhiCObjectExpr};
use phic::core::ast::phic_stmt::PhiCStmt;
use phic::core::function::phic_function::PhiCFunction;
use phic::core::namespace::phic_namespace::PhiCNamespaceMember;
use phic::core::phic_compiler::PhiCCompiler;
use phic::core::value::object::phic_field::PhiCField;
use phic::core::value::phic_type::PhiCType;

pub mod mem;

pub fn main() {
    let mut compiler = PhiCCompiler::new();
    let output = compiler.compile("Main", vec![
        PhiCNamespaceMember::Field(PhiCField::new(
            "Integer",
            IndexMap::from([
                ("int32", PhiCType::Int32),
                ("int64", PhiCType::Int64),
            ])
        )),
        PhiCNamespaceMember::Function(PhiCFunction::new(
            "Main",
            vec![],
            Some(PhiCType::Bool),
            PhiCBlock::new(
                vec![
                    PhiCStmt::Var("i0",PhiCExpr::Object(PhiCObjectExpr::Field("Integer","",Box::new(PhiCExpr::Literal(PhiCLiteralExpr::Int32(10)))))),
                    PhiCStmt::Var("i1",PhiCExpr::Object(PhiCObjectExpr::Field("Integer","",Box::new(PhiCExpr::Literal(PhiCLiteralExpr::Int64(15)))))),
                    PhiCStmt::Return(Some(PhiCExpr::Match(PhiCMatchExpr::new("i1",PhiCMatchCase::Variant("int64"),None))))
                ]
            )
        ))
    ]).unwrap();
    let func_id = output.get_entry_point();
    let func : fn() -> i32 = unsafe { std::mem::transmute(func_id) };
    println!("{}",func());


}
