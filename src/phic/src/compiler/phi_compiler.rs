use crate::compiler::phi_intrinsic::PhiIntrinsic;
use crate::compiler::phi_module::{PhiDecl, PhiModule};
use crate::error::phi_error::{PhiError, PhiErrorType};
use crate::func::phi_func::PhiFunc;
use crate::mem::phi_heap::PhiHeap;
use crate::object::phi_class::PhiClass;
use crate::object::phi_component::PhiComponent;
use crate::object::phi_enum::PhiEnum;
use crate::object::phi_trait::PhiTrait;
use crate::stmt::phi_stmt::PhiStmt;
use crate::sym::phi_symbol_table::PhiSymbolTable;
use crate::sym::phi_var::PhiVar;
use crate::types::phi_type::PhiType;

use cranelift::frontend::{FunctionBuilder, FunctionBuilderContext};
use cranelift::prelude::{
    AbiParam, Configurable, InstBuilder, Signature, StackSlotData, StackSlotKind, settings,
};
use cranelift_jit::{JITBuilder, JITModule};
use cranelift_module::{Linkage, Module, default_libcall_names};
use indexmap::IndexMap;

use crate::compiler::phi_runtime::{phi_alloc, phi_print, phi_reference, phi_release};
use crate::func::phi_context::{PhiContextType, PhiFuncContext};

pub struct PhiCompiler {
    pub heap: PhiHeap,
    pub modules: Vec<PhiModule>,

    pub type_registry: IndexMap<String, PhiType>,
    pub intrinsics: IndexMap<String, PhiIntrinsic>,
}
pub fn generate_type_combinations(types: &[PhiType], count: usize) -> Vec<Vec<PhiType>> {
    if count == 0 {
        return vec![vec![]];
    }

    let mut combinations = Vec::new();
    let sub_combinations = generate_type_combinations(types, count - 1);

    for sub_combo in sub_combinations {
        for type_ in types {
            let mut new_combo = sub_combo.clone();
            new_combo.push(type_.clone());
            combinations.push(new_combo);
        }
    }

    combinations
}
impl PhiCompiler {
    pub fn new() -> PhiCompiler {
        PhiCompiler {
            heap: PhiHeap::new(),
            modules: Vec::new(),
            type_registry: IndexMap::from([
                (String::from("bool"), PhiType::Bool),
                (String::from("char"), PhiType::Char),
                (String::from("float32"), PhiType::Float32),
                (String::from("float64"), PhiType::Float64),
                (String::from("int8"), PhiType::Int8),
                (String::from("int16"), PhiType::Int16),
                (String::from("int32"), PhiType::Int32),
                (String::from("int64"), PhiType::Int64),
            ]),
            intrinsics: IndexMap::new(),
        }
    }
    pub fn register_intrinsic(&mut self, builder: &mut JITBuilder, intrinsic: PhiIntrinsic) {
        builder.symbol(&intrinsic.name, intrinsic.ptr);
        self.intrinsics.insert(intrinsic.name.clone(), intrinsic);
    }
    pub fn builder_of(&mut self) -> JITModule {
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
        builder.symbol("phi_reference", phi_reference as *const u8);
        builder.symbol("phi_release", phi_release as *const u8);
        self.register_intrinsic(&mut builder, PhiIntrinsic::new(
            "Print".to_string(),
            vec![PhiType::Char],
            PhiType::Void,
            phi_print as *const u8,
        ));
        JITModule::new(builder)
    }
    pub fn pass_function_components(&mut self, module: &mut JITModule) -> Result<(), PhiError> {
        'outer0: for func in self.modules.last().unwrap().clone().functions.values() {
            let type_params = func
                .components
                .iter()
                .filter_map(|comp| match &comp {
                    PhiComponent::Type(type_decl) => Some(type_decl.clone()),
                    _ => None,
                })
                .collect::<Vec<_>>();

            for combination in generate_type_combinations(
                &self.type_registry.values().cloned().collect::<Vec<_>>(),
                type_params.len(),
            ) {
                if func.name.contains("<") {
                    continue;
                }
                let mut type_map = IndexMap::new();
                for (i, param) in type_params.iter().enumerate() {
                    type_map.insert(param.clone(), combination[i].clone());
                }
                let type_names: Vec<String> = combination.iter().map(|t| t.to_string()).collect();
                let new_func_name = format!("{}<{}>", func.name, type_names.join(","));

                let mut new_func = func.clone();
                new_func.name = new_func_name;
                if type_params.is_empty() {
                    continue;
                }
                if self
                    .modules
                    .last()
                    .unwrap()
                    .functions
                    .contains_key(&new_func.name)
                {
                    continue 'outer0;
                }
                self.pass_types(&mut new_func.return_type, type_map.clone())?;
                for param in new_func.parameters.iter_mut() {
                    self.pass_types(&mut param.type_, type_map.clone())?;
                }
                new_func.block.pass_types(self, type_map.clone())?;
                println!("{:?}", new_func);
                self.declare_function(module, &mut new_func, PhiContextType::Global)?;
            }
        }
        Ok(())
    }
    pub fn register_type(
        &mut self,
        type_decl: PhiType,
        module: &mut JITModule,
    ) -> Result<(), PhiError> {
        let type_name = type_decl.to_string();
        if self.type_registry.contains_key(&type_name) {
            return Err(PhiError::new(
                format!("Type '{}' is already registered", type_name),
                PhiErrorType::InvalidDeclaration,
            ));
        }
        self.type_registry.insert(type_name, type_decl);

        'outer: for class in self.modules.last().unwrap().clone().classes.values() {
            let type_params = class
                .components
                .iter()
                .filter_map(|comp| match &comp {
                    PhiComponent::Type(type_decl) => Some(type_decl.clone()),
                    _ => None,
                })
                .collect::<Vec<_>>();

            for combination in generate_type_combinations(
                &self.type_registry.values().cloned().collect::<Vec<_>>(),
                type_params.len(),
            ) {
                if class.name.contains("<") {
                    continue;
                }
                let mut type_map = IndexMap::new();
                for (i, param) in type_params.iter().enumerate() {
                    type_map.insert(param.clone(), combination[i].clone());
                }
                let type_names: Vec<String> = combination.iter().map(|t| t.to_string()).collect();
                let new_class_name = format!("{}<{}>", class.name, type_names.join(","));

                let mut new_class = class.clone();
                new_class.name = new_class_name;
                if type_params.is_empty() {
                    continue;
                }
                if self
                    .modules
                    .last()
                    .unwrap()
                    .classes
                    .contains_key(&new_class.name)
                {
                    continue 'outer;
                }
                for property in new_class.properties.iter_mut() {
                    self.pass_types(&mut property.type_, type_map.clone())?;
                }
                for method in new_class.implementation.funcs.iter_mut() {
                    self.pass_types(&mut method.return_type, type_map.clone())?;
                    for param in method.parameters.iter_mut() {
                        self.pass_types(&mut param.type_, type_map.clone())?;
                    }
                    method.block.pass_types(self, type_map.clone())?;
                }
                for constructor in new_class.implementation.constructors.iter_mut() {
                    for param in constructor.parameters.iter_mut() {
                        self.pass_types(&mut param.type_, type_map.clone())?;
                    }
                    constructor.block.pass_types(self, type_map.clone())?;
                }
                println!("{:?}", new_class);
                self.define_class(module, &new_class)?;
            }
        }
        Ok(())
    }

    pub fn pass_types(
        &self,
        type_mut: &mut PhiType,
        type_map: IndexMap<String, PhiType>,
    ) -> Result<(), PhiError> {
        match type_mut {
            PhiType::Ref(inner) | PhiType::Ptr(inner) | PhiType::Span(inner) => {
                self.pass_types(inner, type_map)
            }
            PhiType::Generic(name) => {
                if let Some(replacement) = type_map.get(name) {
                    *type_mut = replacement.clone();
                }
                Ok(())
            }
            PhiType::Class(_, vec) => {
                for arg in vec.iter_mut() {
                    self.pass_types(arg, type_map.clone())?;
                }
                Ok(())
            }
            _ => Ok(()),
        }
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
            .get(&name)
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
                format!("Trait '{}' not found in module '{}'", name, module.name),
                PhiErrorType::InvalidDeclaration,
            ))
            .cloned()
    }
    pub fn declare_function(
        &mut self,
        module: &mut JITModule,
        func: &mut PhiFunc,
        context: PhiContextType,
    ) -> Result<(), PhiError> {
        let mut ctx = module.make_context();
        let mut function_ctx: FunctionBuilderContext = FunctionBuilderContext::new();
        let mut sig = Signature::new(module.isa().default_call_conv());
        let symbol_table = PhiSymbolTable::new();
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
        let mut context = PhiFuncContext::new(context, func.return_type.clone(), symbol_table);
        for (param, value) in func.parameters.iter().zip(block_params.iter()) {
            if let Some(default) = &param.default {
                let value = default.compile_expr(self, module, &mut context, &mut builder)?;
                param.type_.is_type(
                    self,
                    &mut context.symbols,
                    &mut builder,
                    value.type_decl.clone(),
                )?;
            }
            let slot = builder.create_sized_stack_slot(StackSlotData::new(
                StackSlotKind::ExplicitSlot,
                8,
                1,
            ));
            builder.ins().stack_store(*value, slot, 0);
            (&mut context.symbols).insert_var(
                &param.name,
                PhiVar::new(param.type_.clone(), slot, param.mutable),
            );
        }
        if !func.block.is_terminated() {
            if func.return_type == PhiType::Void {
                func.block.statements.push(PhiStmt::Return(None));
            } else {
                return Err(PhiError::new(
                    format!("Function '{}' is missing a return statement", func.name),
                    PhiErrorType::InvalidDeclaration,
                ));
            }
        }
        for stmt in func.block.statements.iter() {
            stmt.compile_stmt(self, module, &mut context, &mut builder, None, None)?;
        }
        func.id = Some(func_id);
        println!("{:?}", ctx.func);
        module.define_function(func_id, &mut ctx).unwrap();
        self.modules
            .last_mut()
            .unwrap()
            .functions
            .insert(func.name.to_string(), func.clone());
        module.clear_context(&mut ctx);
        Ok(())
    }

    pub fn define_class(&mut self, jit: &mut JITModule, class: &PhiClass) -> Result<(), PhiError> {
        let module = self.modules.last_mut().ok_or(PhiError::new(
            "No module loaded".to_string(),
            PhiErrorType::InvalidDeclaration,
        ))?;
        if module.classes.contains_key(&class.name) {
            return Err(PhiError::new(
                format!(
                    "Class '{}' already defined in module '{}'",
                    class.name, module.name
                ),
                PhiErrorType::InvalidDeclaration,
            ));
        }
        module.classes.insert(class.name.clone(), class.clone());
        class.implementation.setup(self, jit, class.name.clone())?;
        self.register_type(PhiType::Class(class.name.clone(),vec![]), jit)?;
        Ok(())
    }
    pub fn define_enum(&mut self, jit: &mut JITModule, enum_: &PhiEnum) -> Result<(), PhiError> {
        let module = self.modules.last_mut().ok_or(PhiError::new(
            "No module loaded".to_string(),
            PhiErrorType::InvalidDeclaration,
        ))?;
        if module.enums.contains_key(&enum_.name) {
            return Err(PhiError::new(
                format!(
                    "Enum '{}' already defined in module '{}'",
                    enum_.name, module.name
                ),
                PhiErrorType::InvalidDeclaration,
            ));
        }
        module.enums.insert(enum_.name.clone(), enum_.clone());
        enum_.implementation.setup(self, jit, enum_.name.clone())?;
        Ok(())
    }
    pub fn define_trait(&mut self, trait_: &PhiTrait) -> Result<(), PhiError> {
        let module = self.modules.last_mut().ok_or(PhiError::new(
            "No module loaded".to_string(),
            PhiErrorType::InvalidDeclaration,
        ))?;
        if module.traits.contains_key(&trait_.name) {
            return Err(PhiError::new(
                format!(
                    "Trait '{}' already defined in module '{}'",
                    trait_.name, module.name
                ),
                PhiErrorType::InvalidDeclaration,
            ));
        }
        module.traits.insert(trait_.name.clone(), trait_.clone());
        Ok(())
    }
    pub fn compile(
        &mut self,
        name: String,
        mut decls: Vec<PhiDecl>,
    ) -> Result<(&PhiModule, JITModule), PhiError> {
        let module = PhiModule::new(name);
        self.modules.push(module);
        let mut object_module = self.builder_of();
        for decl in decls.iter_mut() {
            match decl {
                PhiDecl::Func(func) => {
                    self.declare_function(&mut object_module, func, PhiContextType::Global)?;
                }
                PhiDecl::Class(class) => {
                    self.define_class(&mut object_module, class)?;
                }
                PhiDecl::Enum(enum_) => {
                    self.define_enum(&mut object_module, enum_)?;
                }
                PhiDecl::Trait(trait_) => {
                    self.define_trait(trait_)?;
                }
            }
            self.pass_function_components(&mut object_module)?;
        }
        object_module.finalize_definitions().unwrap();
        Ok((self.modules.last().unwrap(), object_module))
    }
}
