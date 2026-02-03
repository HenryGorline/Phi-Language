use crate::compiler::phi_compiler::PhiCompiler;
use crate::error::phi_error::{PhiError, PhiErrorType};
use crate::expr::phi_expr::PhiExpr;
use crate::expr::phi_value::PhiValue;
use crate::sym::phi_symbol_table::PhiSymbolTable;
use crate::types::phi_type::PhiType;
use cranelift::frontend::FunctionBuilder;
use cranelift::prelude::InstBuilder;
use cranelift::prelude::types::I64;
use cranelift_jit::JITModule;
use cranelift_module::Module;

pub fn compile_call(
    compiler: &mut PhiCompiler,
    module: &mut JITModule,
    symbols: &mut PhiSymbolTable,
    builder: &mut FunctionBuilder,
    string: String,
    args: Vec<PhiExpr>,
) -> Result<PhiValue, PhiError> {
    let func = compiler.get_function(string.clone())?;
    let mut arguments = Vec::new();
    if func.parameters.len() < args.len() {
        return Err(PhiError::new(
            format!(
                "Function '{}' takes {} arguments, but {} arguments were provided",
                string,
                func.parameters.len(),
                args.len()
            ),
            PhiErrorType::InvalidArgument,
        ));
    }
    for (i, param) in func.parameters.iter().enumerate() {
        if let Some(expr) = args.get(i) {
            let default_value =
                expr.compile_expr(compiler, module, symbols, param.type_.clone(), builder)?;
            let value = param
                .type_
                .as_(compiler, symbols, builder, default_value.clone())?;
            arguments.push(value.value);
        } else if let Some(default) = &param.default {
            let default_value =
                default.compile_expr(compiler, module, symbols, param.type_.clone(), builder)?;
            let actual_value =
                param
                    .type_
                    .as_(compiler, symbols, builder, default_value.clone())?;
            arguments.push(actual_value.value);
        } else {
            return Err(PhiError::new(
                format!(
                    "Function '{}' takes {} arguments, but {} arguments were provided",
                    string,
                    func.parameters.len(),
                    args.len()
                ),
                PhiErrorType::InvalidArgument,
            ));
        }
    }
    let id = func.id.unwrap();
    let func_ref = module.declare_func_in_func(id, builder.func);
    let call = builder.ins().call(func_ref, &arguments);
    let ssa = builder.inst_results(call);

    if ssa.len() > 0 {
        Ok(PhiValue::new(ssa[0], func.return_type.clone()))
    } else {
        Ok(PhiValue::new(builder.ins().iconst(I64, 0), PhiType::Void))
    }
}