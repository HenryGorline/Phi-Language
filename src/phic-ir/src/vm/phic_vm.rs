use cranelift_jit::{JITBuilder, JITModule};

use crate::vm::func::phic_extern_func::PhiCIRExternFunc;
use crate::vm::func::phic_func::PhiCIRFunc;
use crate::vm::func::phic_parameter::PhiCIRParameter;
use crate::vm::mem::phic_heap::PhiCHeap;
use crate::vm::object::phic_class::PhiCIRClass;
use crate::vm::object::phic_impl::PhiCIRImpl;
use crate::vm::object::phic_interface::{PhiCIRInterface, PhiCIRInterfaceFunc};
use crate::vm::phic_functions::{phi_alloc, phi_dealloc, phi_in_bounds, phi_print};
use crate::vm::phic_instruction::{PhiCInstruction, PhiCPushOperands, PhiCVarOperands};
use crate::vm::phic_module::PhiCIRModule;
use crate::vm::phic_segment::PhiCSegment;
use crate::vm::phic_thread::{PhiCThread, PhiCThreadContext};
use crate::vm::phic_vm_error::PhiCVMError;
use crate::vm::types::phic_type::PhiCIRType;
use cranelift::codegen::settings;
use cranelift::prelude::{
    AbiParam, Configurable, FunctionBuilder, FunctionBuilderContext, Signature,
};
use cranelift_module::{Linkage, Module, default_libcall_names};
use indexmap::IndexMap;

pub fn phi_jit(vm: &PhiCVM) -> JITModule {
    let mut flag_builder = settings::builder();
    flag_builder.set("use_colocated_libcalls", "false").unwrap();
    flag_builder.set("is_pic", "false").unwrap();
    let isa_builder = cranelift_native::builder().unwrap_or_else(|msg| {
        panic!("Host machine is not supported: {}", msg);
    });
    let isa = isa_builder
        .finish(settings::Flags::new(flag_builder))
        .unwrap();
    let mut builder = JITBuilder::with_isa(isa, default_libcall_names());
    builder.symbol("phi_alloc", phi_alloc as *const u8);
    builder.symbol("phi_dealloc", phi_dealloc as *const u8);
    builder.symbol("phi_in_bounds", phi_in_bounds as *const u8);

    for external in vm.externs.values() {
        builder.symbol(&external.name, external.ptr);
    }
    JITModule::new(builder)
}
pub struct PhiCVM {
    pub externs: IndexMap<String, PhiCIRExternFunc>,
    pub modules: Vec<PhiCIRModule>,
    pub heap: PhiCHeap,
}
impl PhiCVM {
    pub fn new() -> Self {
        let mut externs = IndexMap::new();
        externs.insert(
            "Print".to_string(),
            PhiCIRExternFunc::new(
                "Print".to_string(),
                IndexMap::from([("char".to_string(), PhiCIRType::Char)]),
                vec![],
                phi_print as *const u8,
            ),
        );
        let vm = PhiCVM {
            externs,
            modules: Vec::new(),
            heap: PhiCHeap::new(),
        };
        vm
    }
    pub fn declare_module(&mut self, name: String) {
        self.modules.push(PhiCIRModule::new(name));
    }
    pub fn peek_module(&self) -> Result<&PhiCIRModule, PhiCVMError> {
        self.modules
            .last()
            .ok_or(PhiCVMError::InvalidState("No module loaded".to_string()))
    }
    pub fn peek_module_mut(&mut self) -> Result<&mut PhiCIRModule, PhiCVMError> {
        self.modules
            .last_mut()
            .ok_or(PhiCVMError::InvalidState("No module loaded".to_string()))
    }
    pub fn declare_function(
        &mut self,
        jit: &mut JITModule,
        identifier: String,
        params: IndexMap<String, PhiCIRParameter>,
        return_types: Vec<PhiCIRType>,
        segment: PhiCSegment,
        context: PhiCThreadContext,
    ) -> Result<(), PhiCVMError> {
        let mut new_segment = PhiCSegment::new(vec![]);

        let mut ctx = jit.make_context();
        let mut function_ctx = FunctionBuilderContext::new();
        let mut signature = Signature::new(jit.isa().default_call_conv());
        for param in params.iter() {
            signature
                .params
                .push(AbiParam::new(param.1.type_decl.layout().raw()));
        }
        for ret in return_types.iter() {
            if *ret != PhiCIRType::Void {
                signature.returns.push(AbiParam::new(ret.layout().raw()));
            }
        }
        ctx.func.signature = signature.clone();

        let id = jit
            .declare_function(&identifier, Linkage::Export, &signature)
            .unwrap();

        let mut function_builder = FunctionBuilder::new(&mut ctx.func, &mut function_ctx);
        let entry_block = function_builder.create_block();
        function_builder.switch_to_block(entry_block);
        function_builder.append_block_params_for_function_params(entry_block);
        let values = function_builder.block_params(entry_block).to_vec();
        for (param, value) in params.iter().zip(values.iter()) {
            let var_operands = if param.1.mutable {
                PhiCVarOperands::Untyped(true)
            } else {
                PhiCVarOperands::Untyped(false)
            };
            new_segment.insert(PhiCInstruction::Push(PhiCPushOperands::Direct(
                param.1.type_decl.clone(),
                *value,
            )));
            new_segment.insert(PhiCInstruction::Var(
                param.0.to_string(),
                var_operands,
            ));
        }
        new_segment.instructions.extend(segment.instructions);

        let func = PhiCIRFunc::new(
            identifier.clone(),
            params,
            return_types,
            new_segment.clone(),
        );
        let mut thread = PhiCThread::new(
            func.return_types.clone(),
            context,
            function_builder,
            new_segment,
        );

        thread.compile(self, jit)?;

        jit.define_function(id, &mut ctx).unwrap();

        self.peek_module_mut()?
            .functions
            .insert(identifier.clone(), func);
        self.peek_module_mut()?.function_ids.insert(identifier, id);
        jit.clear_context(&mut ctx);

        Ok(())
    }
    pub fn declare_class(
        &mut self,
        jit: &mut JITModule,
        identifier: String,
        properties: IndexMap<String, PhiCIRParameter>,
        implementation: PhiCIRImpl,
    ) -> Result<(), PhiCVMError> {
        let record = PhiCIRClass::new(identifier.clone(), properties, implementation);
        self.peek_module_mut()?
            .classes
            .insert(identifier, record.clone());
        record.setup(jit, self)?;
        Ok(())
    }
    pub fn declare_interface(
        &mut self,
        _jit: &mut JITModule,
        identifier: String,
        functions: IndexMap<String, PhiCIRInterfaceFunc>,
    ) -> Result<(), PhiCVMError> {
        let interface = PhiCIRInterface::new(identifier.clone(), functions);
        self.peek_module_mut()?
            .interfaces
            .insert(identifier, interface);
        Ok(())
    }
    pub fn get_extern_function(&self, name: &str) -> Result<PhiCIRExternFunc, PhiCVMError> {
        self.externs
            .get(name)
            .cloned()
            .ok_or(PhiCVMError::InvalidIdentifier(format!(
                "External function '{}' not found",
                name
            )))
    }
    pub fn get_function(&self, name: &str) -> Result<PhiCIRFunc, PhiCVMError> {
        self.peek_module()?
            .functions
            .get(name)
            .cloned()
            .ok_or(PhiCVMError::InvalidIdentifier(format!(
                "Function '{}' not found",
                name
            )))
    }
    pub fn get_class(&self, name: &str) -> Result<PhiCIRClass, PhiCVMError> {
        self.peek_module()?
            .classes
            .get(name)
            .cloned()
            .ok_or(PhiCVMError::InvalidIdentifier(format!(
                "Record '{}' not found",
                name
            )))
    }
    pub fn class_implements_interface(&self, class_name: &str, interface_name: &str) -> Result<bool, PhiCVMError> {
        let class = self.get_class(class_name)?;
        let interface = self.peek_module()?.interfaces.get(interface_name)
            .ok_or(PhiCVMError::InvalidIdentifier(format!(
                "Interface '{}' not found", 
                interface_name
            )))?;
        for (method_name, interface_func) in &interface.functions {
            if let Some(class_func) = class.class.functions.get(method_name) {
                if class_func.parameters.len() != interface_func.parameters.len() {
                    return Ok(false);
                }
                for (param_name, class_param) in &class_func.parameters {
                    if let Some(interface_param) = interface_func.parameters.get(param_name) {
                        if class_param.type_decl != interface_param.type_decl {
                            return Ok(false);
                        }
                    } else {
                        return Ok(false);
                    }
                }
                if class_func.return_types != interface_func.return_types {
                    return Ok(false);
                }
            } else {
                return Ok(false);
            }
        }
        Ok(true)
    }
}
