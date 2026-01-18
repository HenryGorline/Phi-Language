
use crate::error::phi_error::{PhiError, PhiErrorType};
use crate::func::phi_func::PhiFunc;
use crate::object::phi_trait::PhiTrait;
use crate::sym::phi_parameter::PhiParameter;
use crate::mem::phi_heap::PhiHeap;
use crate::object::phi_enum::PhiEnum;
use crate::object::phi_class::PhiClass;
use crate::object::phi_impl::PhiImpl;
use crate::compiler::phi_module::{PhiDecl, PhiModule};
use crate::sym::phi_symbol_table::PhiSymbolTable;
use crate::sym::phi_var::PhiVar;
use crate::types::phi_type::{PhiType};

use cranelift::frontend::{FunctionBuilder, FunctionBuilderContext};
use cranelift::prelude::{
    AbiParam, Configurable, InstBuilder, Signature, StackSlotData, StackSlotKind, settings,
};
use cranelift_module::{Linkage, Module, default_libcall_names};
use cranelift_object::{ObjectBuilder, ObjectModule, ObjectProduct};
use indexmap::IndexMap;
use crate::compiler::intrinsic::Intrinsic;
use crate::object::phi_object::PhiObject;
use crate::compiler::runtime::{phi_alloc, phi_bounds, phi_concat_string, phi_len_string, phi_print_out, phi_reference, phi_release, phi_throw, phi_throw_enum_error, phi_write_bool, phi_write_char, phi_write_float, phi_write_int};

pub struct PhiCompiler {
    pub heap: PhiHeap,
    pub modules: Vec<PhiModule>,

    pub intrinsics: IndexMap<String,Intrinsic>
}
impl PhiCompiler {
    pub fn new() -> PhiCompiler {
        PhiCompiler {
            heap: PhiHeap::new(),
            modules: Vec::new(),
            intrinsics: IndexMap::new()
        }
    }
    pub fn builder_of(&mut self,name:String) -> ObjectModule{
        let mut flag_builder = settings::builder();
        flag_builder.set("use_colocated_libcalls", "false").unwrap();
        flag_builder.set("is_pic", "false").unwrap();
        let isa_builder = cranelift_native::builder().unwrap_or_else(|msg| {
            panic!("Host machine is not supported: {}", msg);
        });
        let isa = isa_builder
            .finish(settings::Flags::new(flag_builder))
            .unwrap();
        let mut builder = ObjectBuilder::new(isa.clone(),name, default_libcall_names());

        ObjectModule::new(builder.unwrap())
    }
    pub fn get_function(&self, name: String) -> Result<PhiFunc, PhiError> {
        let module = self.modules.last().ok_or(PhiError::new(
            "No module loaded".to_string(),
            PhiErrorType::InvalidDeclaration,
        ))?;
        module
            .functions
            .get(&name)
            .ok_or(PhiError::new(
                format!("Function '{}' not found in module '{}'", name, module.name),
                PhiErrorType::InvalidDeclaration,
            ))
            .cloned()
    }
    pub fn get_class(&self, name: String) -> Result<PhiClass, PhiError> {
        let module = self.modules.last().ok_or(PhiError::new(
            "No module loaded".to_string(),
            PhiErrorType::InvalidDeclaration,
        ))?;
        module
            .classes
            .get(   &name)
            .ok_or(PhiError::new(
                format!("Class '{}' not found in module '{}'", name, module.name),
                PhiErrorType::InvalidDeclaration,
            ))
            .cloned()
    }
    pub fn get_enum(&self, name: String) -> Result<PhiEnum, PhiError> {
        let module = self.modules.last().ok_or(PhiError::new(
            "No module loaded".to_string(),
            PhiErrorType::InvalidDeclaration,
        ))?;
        module
            .enums
            .get(&name)
            .ok_or(PhiError::new(
                format!("Enum '{}' not found in module '{}'", name, module.name),
                PhiErrorType::InvalidDeclaration,
            ))
            .cloned()
    }
    pub fn get_trait(&self, name: String) -> Result<PhiTrait, PhiError> {
        let module = self.modules.last().ok_or(PhiError::new(
            "No module loaded".to_string(),
            PhiErrorType::InvalidDeclaration,
        ))?;
        module
            .traits
            .get(&name)
            .ok_or(PhiError::new(
                format!("Enum '{}' not found in module '{}'", name, module.name),
                PhiErrorType::InvalidDeclaration,
            ))
            .cloned()
    }
    pub fn declare_module(&mut self, phi_module: PhiModule) -> Result<(), PhiError> {
        self.modules.push(phi_module.clone());
        Ok(())
    }
    pub fn declare_function(&mut self, module: &mut ObjectModule,mut func: PhiFunc) -> Result<PhiFunc, PhiError> {
        let mut ctx = module.make_context();
        let mut function_ctx: FunctionBuilderContext = FunctionBuilderContext::new();
        let mut sig = Signature::new(module.isa().default_call_conv());
        let mut symbol_table = PhiSymbolTable::new();
        for param in func.parameters.iter() {
            sig.params.push(AbiParam::new(param.type_.to_raw()?));
        }
        if func.return_type != PhiType::Void {
            sig.returns.push(AbiParam::new(func.return_type.to_raw()?));
        }
        ctx.func.signature = sig.clone();

        let func_id = module
            .declare_function(&func.name, Linkage::Export, &sig)
            .unwrap();
        let mut builder = FunctionBuilder::new(&mut ctx.func, &mut function_ctx);
        let entry_block = builder.create_block();
        builder.append_block_params_for_function_params(entry_block);
        builder.switch_to_block(entry_block);
        let block_params: Vec<cranelift::prelude::Value> =
            builder.block_params(entry_block).to_vec();
        for (param, value) in func.parameters.iter().zip(block_params.iter()) {
            if let Some(default) = &param.default {
                let value = default.compile_expr(
                    self,
                    module,
                    &mut symbol_table,
                    param.type_.clone(),
                    &mut builder,
                )?;
                if !param.type_.is(self, &mut symbol_table, &mut builder,value.type_decl.clone())? {
                    return Err(PhiError::new(
                        format!(
                            "Function parameter '{}' has a default value that is not assignable to its type: {}",
                            param.name,
                            value.type_decl.to_string()
                        ),
                        PhiErrorType::InvalidDeclaration,
                    ));
                }
            }
            let slot = builder.create_sized_stack_slot(StackSlotData::new(
                StackSlotKind::ExplicitSlot,
                param.type_.size(&self)? as u32,
                1,
            ));
            builder.ins().stack_store(*value, slot, 0);
            symbol_table.insert_var(
                &param.name,
                PhiVar::new(param.type_.clone(), slot, false),
            );
        }
        for stmt in func.block.statements.iter() {
            stmt.compile_stmt(
                self,
                module,
                &mut symbol_table,
                func.return_type.clone(),
                &mut builder,
                None,
                None,
            )?;
        }
        func.id = Some(func_id);
        module.define_function(func_id, &mut ctx).unwrap();
        self.modules
            .last_mut()
            .unwrap()
            .functions
            .insert(func.name.to_string(), func.clone());
        module.clear_context(&mut ctx);
        Ok(func)
    }
    pub fn declare_class(&mut self,module: &mut ObjectModule, class:PhiClass) -> Result<(), PhiError> {
        self.modules
            .last_mut()
            .unwrap()
            .classes
            .insert(class.name.clone(), class.clone());
        class.object.implementation.setup(self,class.traits,module, class.name,vec![])?;
        Ok(())
    }
    pub fn declare_enum(&mut self,module: &mut ObjectModule, enum_:PhiEnum) -> Result<(), PhiError> {
        self.modules
            .last_mut()
            .unwrap()
            .enums
            .insert(enum_.name.clone(), enum_.clone());
        enum_.object.implementation.setup(self,enum_.traits,module, enum_.name,vec![])?;
        Ok(())
    }
    pub fn compile(&mut self, module: PhiModule) -> Result<ObjectProduct, PhiError> {
        self.modules.push(module.clone());
        let mut object_module = self.builder_of(module.name);
        for decl in module.decls.iter(){
            match decl{
                PhiDecl::Func(func) =>{
                    self.declare_function(&mut object_module, func.clone())?;
                }
                PhiDecl::Class(class) =>{
                    self.declare_class(&mut object_module,class.clone())?;
                }
                PhiDecl::Enum(enum_) =>{
                    self.declare_enum(&mut object_module,enum_.clone())?;
                }
                _ =>{

                }
            }
        }
        Ok(object_module.finish())
    }
}