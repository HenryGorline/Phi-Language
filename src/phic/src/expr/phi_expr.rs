use crate::compiler::phi_compiler::PhiCompiler;
use crate::error::phi_error::{PhiError, PhiErrorType};
use crate::expr::phi_value::PhiValue;
use crate::stmt::phi_calls::compile_call;
use crate::sym::phi_symbol_table::PhiSymbolTable;
use crate::types::phi_type::PhiType;
use crate::types::pointer_data::{AddressType, PointerData};
use cranelift::frontend::FunctionBuilder;
use cranelift::prelude::types::{I8, I64};
use cranelift::prelude::{FloatCC, InstBuilder, IntCC, MemFlags};
use cranelift_jit::JITModule;

#[derive(Clone, Debug, PartialEq)]
pub enum PhiExpr {
    Bool(bool),
    Byte(i8),
    Char(char),
    Int(i64),
    Num(f64),

    Qualifier(String),
    RefQualifier(String),

    Call(String, Vec<PhiExpr>)
}

impl PhiExpr {
    pub fn is_immediate(&self, symbols: &mut PhiSymbolTable) -> bool {
        match self {
            PhiExpr::Bool(_) => true,
            PhiExpr::Byte(_) => true,
            PhiExpr::Char(_) => true,
            PhiExpr::Int(_) => true,
            PhiExpr::Num(_) => true,
            PhiExpr::Qualifier(name) => {
                if let Ok(_) = symbols.get_value(name) {
                    return true;
                }
                false
            }
            _ => false,
        }
    }
    pub fn compile_expr(
        &self,
        compiler: &mut PhiCompiler,
        module: &mut JITModule,
        symbols: &mut PhiSymbolTable,
        return_type: PhiType,
        builder: &mut FunctionBuilder,
    ) -> Result<PhiValue, PhiError> {
        match self {
            PhiExpr::Bool(b) => {
                let ssa = builder.ins().iconst(I8, *b as i64);
                Ok(PhiValue::new(ssa, PhiType::Bool))
            }
            PhiExpr::Byte(b) => {
                let ssa = builder.ins().iconst(I8, *b as i64);
                Ok(PhiValue::new(ssa, PhiType::Int8))
            }
            PhiExpr::Char(c) => {
                let ssa = builder.ins().iconst(I8, *c as i64);
                Ok(PhiValue::new(ssa, PhiType::Char))
            }
            PhiExpr::Int(i) => {
                let ssa = builder.ins().iconst(I64, *i);
                Ok(PhiValue::new(ssa, PhiType::Int64))
            }
            PhiExpr::Num(f) => {
                let ssa = builder.ins().f64const(*f);
                Ok(PhiValue::new(ssa, PhiType::Float64))
            }
            PhiExpr::Qualifier(name) => {
                if symbols.has_value(name) {
                    let var = symbols.get_value(name)?.clone();
                    let value = var.compile_expr(compiler, module, symbols, return_type, builder)?;
                    Ok(value)
                } else {
                    let var = symbols.get_var(name)?.clone();
                    match var.type_decl.clone() {
                        PhiType::Ref(ptr_data) => {
                            let ssa = builder.ins().stack_load(I64, var.slot, 0);
                            let loaded = builder.ins().load(
                                ptr_data.type_.to_raw()?,
                                MemFlags::new(),
                                ssa,
                                0,
                            );
                            Ok(PhiValue::new(loaded, *ptr_data.type_))
                        }
                        _ => {
                            let ssa =
                                builder
                                    .ins()
                                    .stack_load(var.type_decl.to_raw()?, var.slot, 0);
                            Ok(PhiValue::new(ssa, var.type_decl))
                        }
                    }
                }
            }
            PhiExpr::RefQualifier(name) => {
                let var = symbols.get_var(name)?.clone();
                let addr = builder.ins().stack_addr(I64, var.slot, 0);
                Ok(PhiValue::new(
                    addr,
                    PhiType::Ref(PointerData::new(
                        Box::new(var.type_decl.clone()),
                        AddressType::Stack,
                    )),
                ))
            }
            PhiExpr::Call(name, args) => compile_call(
                compiler,
                module,
                symbols,
                builder,
                name.clone(),
                args.clone(),
            ),
        }
    }
}
