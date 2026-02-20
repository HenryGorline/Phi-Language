use cranelift_jit::{JITBuilder, JITModule};

use crate::vm::ir::phic_func::PhiCIRFunc;
use crate::vm::ir::phic_identifier::PhiCIdentifier;
use crate::vm::phic_thread::PhiCThread;
use std::collections::HashMap;
use cranelift::codegen::settings;
use cranelift::prelude::{AbiParam, Configurable, FunctionBuilder, FunctionBuilderContext, Signature};
use cranelift_module::{FuncId, Linkage, Module, default_libcall_names};
use crate::types::phic_type::PhiCType;
use crate::vm::phic_segment::PhiCSegment;

pub fn initialize_phi_module() -> JITModule{
    let mut flag_builder = settings::builder();
    flag_builder.set("use_colocated_libcalls", "false").unwrap();
    flag_builder.set("is_pic", "false").unwrap();
    let isa_builder = cranelift_native::builder().unwrap_or_else(|msg| {
        panic!("Host machine is not supported: {}", msg);
    });
    let isa = isa_builder
        .finish(settings::Flags::new(flag_builder))
        .unwrap();
    let builder = JITBuilder::with_isa(isa, default_libcall_names());
    JITModule::new(builder)
}
#[derive(Clone, Debug, PartialEq)]
pub struct PhiCVM<'a> {
    pub functions: HashMap<PhiCIdentifier<'a>, PhiCIRFunc<'a>>,
    pub function_ids: HashMap<PhiCIdentifier<'a>, FuncId>
}
impl<'a> PhiCVM<'a> {
    pub fn new() -> Self {
        PhiCVM {
            functions: HashMap::new(),
            function_ids: HashMap::new(),
            
        }
    }
    pub fn define_function(&mut self, module:&mut JITModule,name:PhiCIdentifier<'a>,params:&'a [PhiCType],return_types:&'a [PhiCType],segment:PhiCSegment<'a>){
        let func = PhiCIRFunc::new(name,params,return_types,segment);
        
        let mut ctx = module.make_context();
        let mut function_ctx = FunctionBuilderContext::new();
        let mut signature = Signature::new(module.isa().default_call_conv());
        for param in func.parameters.iter() {
            signature.params.push(AbiParam::new(param.raw()));
        }
        for ret in func.return_types.iter() {
            signature.returns.push(AbiParam::new(ret.raw()));
        }
        ctx.func.signature = signature.clone();

        let mut function_builder = FunctionBuilder::new(&mut ctx.func, &mut function_ctx);

        let id = module.declare_function(&name.to_string(), Linkage::Export, &signature).unwrap();
        
        let entry_block = function_builder.create_block();
        function_builder.append_block_params_for_function_params(entry_block);
        function_builder.switch_to_block(entry_block);

        let mut thread = PhiCThread::new(func.return_types,function_builder,segment);
        let result = thread.compile(self,module);
        if result.is_err(){
            return;
        }
        println!("{:?}",ctx.func.display().to_string());

        module.define_function(id, &mut ctx).unwrap();
        module.clear_context(&mut ctx);

        self.functions.insert(name,func);
        self.function_ids.insert(name,id);
    }

}
