use cranelift_jit::{JITBuilder, JITModule};

use crate::vm::ir::phic_func::PhiCIRFunc;
use crate::vm::ir::phic_identifier::PhiCIdentifier;
use crate::vm::mem::phic_heap::PhiCHeap;
use crate::vm::phic_functions::{phi_alloc, phi_dealloc};
use crate::vm::phic_segment::PhiCSegment;
use crate::vm::phic_thread::PhiCThread;
use crate::vm::phic_vm_error::PhiCVMError;
use cranelift::codegen::settings;
use cranelift::prelude::{
    AbiParam, Configurable, FunctionBuilder, FunctionBuilderContext, Signature,
};
use cranelift_module::{FuncId, Linkage, Module, default_libcall_names};
use std::collections::HashMap;
use indexmap::IndexMap;
use crate::types::phic_type_decl::PhiCTypeDecl;
use crate::vm::phic_instruction::PhiCInstruction;

pub fn initialize_phi_module() -> JITModule {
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
    JITModule::new(builder)
}
#[derive(Clone, Debug, PartialEq)]
pub struct PhiCVM<'a> {
    pub functions: HashMap<PhiCIdentifier<'a>, PhiCIRFunc<'a>>,
    pub function_ids: HashMap<PhiCIdentifier<'a>, FuncId>,

    pub types: HashMap<PhiCIdentifier<'a>, PhiCTypeDecl>,
    pub heap:PhiCHeap
}
impl<'a> PhiCVM<'a>{
    pub fn new() -> Self {
        let vm = PhiCVM {
            functions: HashMap::new(),
            function_ids: HashMap::new(),
            types: HashMap::new(),
            heap: PhiCHeap::new(),
        };
        
        vm
    }

    pub fn declare_function(
        &mut self,
        module: &mut JITModule,
        identifier: PhiCIdentifier<'a>,
        params: IndexMap<PhiCIdentifier<'a>,PhiCTypeDecl>,
        return_types: Vec<PhiCTypeDecl>,
        segment: PhiCSegment<'a>
    ) {
        let mut new_segment = PhiCSegment::new(vec![PhiCInstruction::Reg(PhiCIdentifier::new("abx"))]);

        let mut ctx = module.make_context();
        let mut function_ctx = FunctionBuilderContext::new();
        let mut signature = Signature::new(module.isa().default_call_conv());
        for param in params.iter() {
            signature.params.push(AbiParam::new(param.1.layout().raw()));
        }
        for ret in return_types.iter() {
            signature.returns.push(AbiParam::new(ret.layout().raw()));
        }
        ctx.func.signature = signature.clone();

        let mut function_builder = FunctionBuilder::new(&mut ctx.func, &mut function_ctx);

        let id = module
            .declare_function(&identifier.string, Linkage::Export, &signature)
            .unwrap();

        let entry_block = function_builder.create_block();
        function_builder.append_block_params_for_function_params(entry_block);
        let values = function_builder.block_params(entry_block).to_vec();
        for (param,value) in params.iter().zip(values.iter()) {
            new_segment.insert(PhiCInstruction::Push(PhiCIdentifier::new("abx"),param.1.clone(),*value));
            new_segment.insert(PhiCInstruction::Var(param.0.clone(),PhiCIdentifier::new("abx")));
        }
        new_segment.instructions.extend(segment.instructions);
        function_builder.switch_to_block(entry_block);

        let func = PhiCIRFunc::new(identifier, params, return_types, new_segment.clone());
        let mut thread = PhiCThread::new(func.return_types.clone(), function_builder, new_segment);
        let result = thread.compile(self, module);
        if result.is_err() {
            println!("{:?}",result.unwrap_err());
            return;
        }
        println!("{:?}",ctx.func.display().to_string());

        module.define_function(id, &mut ctx).unwrap();
        module.clear_context(&mut ctx);

        self.functions.insert(identifier, func);
        self.function_ids.insert(identifier, id);
    }
    pub fn get_type(&self, name:&str) -> Result<PhiCTypeDecl, PhiCVMError> {
        self.types.get(&PhiCIdentifier::new(name)).cloned().ok_or(PhiCVMError::InvalidIdentifier)
    }
}
