use phic_ast::ast::phic_block::PhiCBlock;
use phic_ast::ast::phic_stmt::PhiCVarData;
use phic_ast::ast::{phic_expr::PhiCExpr, phic_stmt::PhiCStmt};
use phic_ast::compiler::phic_compiler::PhiCCompiler;
use phic_ir::indexmap::IndexMap;
use phic_ir::vm::phic_vm::{PhiCVM, initialize_phi_module};
use phic_ir::vm::types::phic_type::PhiCIRType;

fn main() {
    let statements0 = vec![
        PhiCStmt::Guard(None,PhiCExpr::Neq(Box::new(PhiCExpr::Qualifier("denom")),Box::new(PhiCExpr::Int32(0))),PhiCExpr::Int32(0),vec![]),
        PhiCStmt::Return(PhiCExpr::Div(Box::new(PhiCExpr::Qualifier("num")),Box::new(PhiCExpr::Qualifier("denom")))),
    ];
    let mut module = initialize_phi_module();
    let mut compiler = PhiCCompiler::new();
    compiler
        .declare_function(
            &mut module,
            "FuncA",
            IndexMap::from([("num", PhiCIRType::Int32), ("denom", PhiCIRType::Int32)]),
            PhiCIRType::Int32,
            PhiCBlock::new(statements0),
        )
        .unwrap();
    let statements1 = vec![PhiCStmt::Return(PhiCExpr::Call(
        "FuncA",
        vec![PhiCExpr::Int32(20), PhiCExpr::Int32(0)],
    ))];
    compiler
        .declare_function(
            &mut module,
            "FuncB",
            IndexMap::new(),
            PhiCIRType::Int32,
            PhiCBlock::new(statements1),
        )
        .unwrap();

    module.finalize_definitions().unwrap();
    let finalize = module.get_finalized_function(compiler.vm.function_ids["FuncB"]);
    let function: fn() -> i32 = unsafe { std::mem::transmute(finalize) };
    println!("{}", function());
}
