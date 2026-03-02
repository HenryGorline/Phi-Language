use cranelift_jit::{JITBuilder, JITModule};

use crate::vm::func::phic_func::PhiCIRFunc;
use crate::vm::mem::phic_heap::PhiCHeap;
use crate::vm::phic_functions::{phi_alloc, phi_dealloc, phi_in_bounds};
use crate::vm::phic_segment::PhiCSegment;
use crate::vm::phic_thread::PhiCThread;
use cranelift::codegen::settings;
use cranelift::prelude::{
    AbiParam, Configurable, FunctionBuilder, FunctionBuilderContext, Signature,
};
use cranelift_module::{FuncId, Linkage, Module, default_libcall_names};
use std::collections::HashMap;
use indexmap::IndexMap;
use crate::vm::types::phic_type::PhiCIRType;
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
    builder.symbol("phi_in_bounds", phi_in_bounds as *const u8);
    JITModule::new(builder)
}
pub struct PhiCModule<'a> {
    pub name: &'a str,
    pub functions: HashMap<&'a str, PhiCIRFunc<'a>>,
    pub function_ids: HashMap<&'a str, FuncId>,

    pub types: HashMap<&'a str, PhiCIRType<'a>>,
    pub heap:PhiCHeap
}
impl<'a> PhiCModule<'a>{
    pub fn new(name:&'a str) -> Self {
        let vm = PhiCModule {
            name,
            functions: HashMap::new(),
            function_ids: HashMap::new(),
            types: HashMap::new(),
            heap: PhiCHeap::new(),
        };

        vm
    }

    pub fn declare_function(
        &mut self,
        jit:&mut JITModule,
        identifier: &'a str,
        params: IndexMap<&'a str,PhiCIRType<'a>>,
        return_types: Vec<PhiCIRType<'a>>,
        segment: PhiCSegment<'a>
    ) {
        let mut new_segment = PhiCSegment::new(vec![]);

        let mut ctx = jit.make_context();
        let mut function_ctx = FunctionBuilderContext::new();
        let mut signature = Signature::new(jit.isa().default_call_conv());
        for param in params.iter() {
            signature.params.push(AbiParam::new(param.1.layout().raw()));
        }
        for ret in return_types.iter() {
            if *ret != PhiCIRType::Void{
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
        for (param,value) in params.iter().zip(values.iter()) {
            new_segment.insert(PhiCInstruction::Push(param.1.clone(),*value));
            new_segment.insert(PhiCInstruction::Var(None,param.0,true));
        }
        new_segment.instructions.extend(segment.instructions);

        let func = PhiCIRFunc::new(identifier, params, return_types, new_segment.clone());
        let mut thread = PhiCThread::new(func.return_types.clone(), function_builder, new_segment);

        let result = thread.compile(self, jit);
        if result.is_err() {
            println!("{:?}",result.unwrap_err());
            return;
        }
        
        println!("{:?}",ctx.func.display().to_string());

        jit.define_function(id, &mut ctx).unwrap();

        self.functions.insert(identifier, func);
        self.function_ids.insert(identifier, id);
        jit.clear_context(&mut ctx);
    }
}
