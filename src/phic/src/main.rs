use indexmap::IndexMap;
use phic::core::ast::phic_block::PhiCBlock;
use phic::core::ast::phic_expr::{PhiCBinaryExpr, PhiCCallableExpr, PhiCExpr, PhiCLiteralExpr, PhiCObjectExpr, PhiCQualifierExpr};
use phic::core::ast::phic_parameter::PhiCParameter;
use phic::core::ast::phic_stmt::PhiCStmt;
use phic::core::function::phic_function::PhiCFunction;
use phic::core::namespace::phic_namespace::PhiCNamespaceMember;
use phic::core::phic_compiler::PhiCCompiler;
use phic::core::value::object::phic_class::{PhiCClass, PhiCProperty};
use phic::core::value::object::phic_field::PhiCEnum;
use phic::core::value::phic_type::PhiCType;

pub mod mem;

pub fn main() {
    let mut compiler = PhiCCompiler::new();
    let output = compiler.compile("Main", vec![
        PhiCNamespaceMember::Enum(PhiCEnum::new(
            "Integer",
            IndexMap::from([
                ("int32", PhiCProperty::new(PhiCType::Int32)),
                ("int64", PhiCProperty::new(PhiCType::Int64)),
            ])
        )),
        PhiCNamespaceMember::Function(PhiCFunction::new(
            "Main",
            vec![],
            Some(PhiCType::Enum("Integer")),
            PhiCBlock::new(
                vec![
                    PhiCStmt::Var("i",PhiCExpr::Object(PhiCObjectExpr::Enum("Integer","",Box::new(PhiCExpr::Literal(PhiCLiteralExpr::Int32(10)))))),
                    PhiCStmt::Return(Some(PhiCExpr::Qualifier(PhiCQualifierExpr::Variable("i"))))
                ]
            )
        ))
    ]).unwrap();
    let func_id = output.get_entry_point();
    let func : fn() -> i32 = unsafe { std::mem::transmute(func_id) };
    println!("{}",func());


}
