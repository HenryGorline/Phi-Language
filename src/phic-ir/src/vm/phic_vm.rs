use cranelift_jit::{JITBuilder, JITModule};

use crate::types::phic_type_def::PhiCTypeDef;
use crate::types::phic_type_layout::{PhiCTypeLayout};
use crate::vm::ir::phic_func::PhiCIRFunc;
use crate::vm::ir::phic_identifier::PhiCIdentifier;
use crate::vm::mem::phic_heap::PhiCHeap;
use crate::vm::phic_functions::{phi_alloc, phi_dealloc};
use crate::vm::phic_segment::PhiCSegment;
use crate::vm::phic_thread::PhiCThread;
use cranelift::codegen::settings;
use cranelift::prelude::{
    AbiParam, Configurable, FunctionBuilder, FunctionBuilderContext, Signature,
};
use cranelift_module::{FuncId, Linkage, Module, default_libcall_names};
use std::collections::HashMap;
use cranelift::prelude::types::{F32, F64, I16, I32, I64, I8};
use crate::types::phic_type_decl::PhiCTypeDecl;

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

    pub types: HashMap<PhiCIdentifier<'a>, PhiCTypeDecl<'a>>,
}
impl<'a> PhiCVM<'a> {
    pub fn new() -> Self {
        let mut vm = PhiCVM {
            functions: HashMap::new(),
            function_ids: HashMap::new(),
            types: HashMap::new(),
        };
        vm.declare_type(PhiCIdentifier::new("bool"),PhiCTypeLayout::Value(I8));
        vm.declare_type(PhiCIdentifier::new("char"),PhiCTypeLayout::Value(I16));
        vm.declare_type(PhiCIdentifier::new("float32"),PhiCTypeLayout::Value(F32));
        vm.declare_type(PhiCIdentifier::new("float64"),PhiCTypeLayout::Value(F64));
        vm.declare_type(PhiCIdentifier::new("int8"),PhiCTypeLayout::Value(I8));
        vm.declare_type(PhiCIdentifier::new("int16"),PhiCTypeLayout::Value(I16));
        vm.declare_type(PhiCIdentifier::new("int32"),PhiCTypeLayout::Value(I32));
        vm.declare_type(PhiCIdentifier::new("int64"),PhiCTypeLayout::Value(I64));
        vm
    }
    pub fn declare_type(&mut self, identifier: PhiCIdentifier<'a>, layout: PhiCTypeLayout) {
        
    }
    pub fn declare_function(
        &mut self,
        module: &mut JITModule,
        identifier: PhiCIdentifier<'a>,
        params: Vec<PhiCTypeDef>,
        return_types: Vec<PhiCTypeDef>,
        segment: PhiCSegment<'a>,
    ) {
        let func = PhiCIRFunc::new(identifier, params, return_types, segment.clone());

        let mut ctx = module.make_context();
        let mut function_ctx = FunctionBuilderContext::new();
        let mut signature = Signature::new(module.isa().default_call_conv());
        for param in func.parameters.iter() {
            signature.params.push(AbiParam::new(param.layout().raw()));
        }
        for ret in func.return_types.iter() {
            signature.returns.push(AbiParam::new(ret.layout.raw()));
        }
        ctx.func.signature = signature.clone();

        let mut function_builder = FunctionBuilder::new(&mut ctx.func, &mut function_ctx);

        let id = module
            .declare_function(&identifier.string, Linkage::Export, &signature)
            .unwrap();

        let entry_block = function_builder.create_block();
        function_builder.append_block_params_for_function_params(entry_block);
        function_builder.switch_to_block(entry_block);

        let mut thread = PhiCThread::new(func.return_types.clone(), function_builder, segment);
        let result = thread.compile(self, module);
        if result.is_err() {
            return;
        }

        module.define_function(id, &mut ctx).unwrap();
        module.clear_context(&mut ctx);

        self.functions.insert(identifier, func);
        self.function_ids.insert(identifier, id);
    }
}
