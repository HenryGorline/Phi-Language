use phic_ast::ast::{phic_expr::PhiCExpr, phic_stmt::PhiCStmt};
use phic_ast::ast::phic_block::PhiCBlock;
use phic_ast::ast::phic_stmt::PhiCVarData;
use phic_ast::compiler::phic_compiler::PhiCCompiler;
use phic_ir::indexmap::IndexMap;
use phic_ir::vm::phic_vm::{initialize_phi_module, PhiCVM};
use phic_ir::vm::types::phic_type::PhiCIRType;

fn main() {
    let statements0 = vec![
        PhiCStmt::If(None,PhiCExpr::Gt(Box::new(PhiCExpr::Int32(1)),Box::new(PhiCExpr::Int32(0))),vec![PhiCStmt::Return(PhiCExpr::Int32(10))],None),
        PhiCStmt::Return(PhiCExpr::Int32(5))
    ];
    let mut module=  initialize_phi_module();
    let mut compiler = PhiCCompiler::new();
    compiler.declare_function(&mut module,"A",IndexMap::from([("x",PhiCIRType::Int32)]),PhiCIRType::Int32,PhiCBlock::new(statements0)).unwrap();
}