use phic_ast::ast::{phic_expr::PhiCExpr, phic_stmt::PhiCStmt};
use phic_ir::types::phic_type_decl::PhiCTypeDecl;
use phic_ir::vm::ir::phic_identifier::PhiCIdentifier;
use phic_ir::vm::phic_segment::PhiCSegment;
use phic_ir::vm::phic_vm::{initialize_phi_module, PhiCVM};

fn main() {
    let statements = vec![
        PhiCStmt::VarDecl("x",PhiCExpr::Int32(1)),
        PhiCStmt::Assign("x",PhiCExpr::Int32(2)),
        PhiCStmt::Return(PhiCExpr::Qualifier("x")),
    ];
    let mut segment = PhiCSegment::registered();
    for statement in statements {
        statement.compile(&mut segment).unwrap();
    }
    println!("{:?}",segment);
    let mut vm = PhiCVM::new();
    let mut module=  initialize_phi_module();
    vm.declare_function(&mut module,PhiCIdentifier::new("main"),vec![],vec![PhiCTypeDecl::Int32],segment);
}