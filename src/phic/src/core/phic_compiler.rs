use crate::core::ast::phic_stmt::PhiCStmt;
use crate::core::error::phic_error::{PhiCError, PhiCErrorType};
use crate::core::function::phic_context::{PhiCContext, PhiCContextType};
use crate::core::function::phic_function::PhiCFunction;
use crate::core::namespace::phic_namespace::{PhiCNamespace, PhiCNamespaceMember};
use crate::core::namespace::phic_output::PhiCOutput;
use crate::core::phic_runtime::register_jit;
use crate::core::phic_tests::PhiCTests;
use crate::core::symbol::phic_symbol_table::PhiCSymbolTable;
use crate::core::symbol::phic_var::{PhiCVar, PhiCVarType};
use crate::core::value::object::phic_class::PhiCClass;
use crate::mem::phic_mem_heap::PhiCMemHeap;
use cranelift::frontend::{FunctionBuilder, FunctionBuilderContext};
use cranelift::prelude::{AbiParam, InstBuilder, Signature, StackSlotData, StackSlotKind};
use cranelift_jit::JITModule;
use cranelift_module::{Linkage, Module};
use crate::core::ast::phic_parameter::PhiCParameter;
use crate::core::function::phic_method::PhiCMethod;
use crate::core::value::object::phic_field::PhiCField;
use crate::core::value::phic_type::PhiCType;

pub struct PhiCCompiler<'a> {
    pub heap: PhiCMemHeap,
    pub namespaces: Vec<PhiCNamespace<'a>>,
}
impl<'a> PhiCCompiler<'a> {
    pub fn new() -> Self {
        Self {
            heap: PhiCMemHeap::new(1024),
            namespaces: Vec::new()
        }
    }
    pub fn concat(&self,left:&'a str,right:&'a str,buffer:&'a mut String) -> &'a str{
        buffer.clear();
        buffer.push_str(left);
        buffer.push_str(right);
        buffer.as_str()
    }
    pub fn get_function(&self,name: &'a str) -> Result<PhiCFunction<'a>, PhiCError> {
        self.namespaces.last().unwrap().functions.get(name).ok_or(PhiCError::new(PhiCErrorType::UnknownIdentifier, format!("Function '{}' not found", name))).cloned()
    }
    pub fn get_class(&self,name: &'a str) -> Result<PhiCClass<'a>, PhiCError> {
        self.namespaces.last().unwrap().classes.get(name).ok_or(PhiCError::new(PhiCErrorType::UnknownIdentifier, format!("Class '{}' not found", name))).cloned()
    }
    pub fn get_class_mut(&mut self,name: &'a str) -> Result<&mut PhiCClass<'a>, PhiCError> {
        self.namespaces.last_mut().unwrap().classes.get_mut(name).ok_or(PhiCError::new(PhiCErrorType::UnknownIdentifier, format!("Class '{}' not found", name)))
    }
    pub fn get_field(&self,name: &'a str) -> Result<PhiCField<'a>, PhiCError> {
        self.namespaces.last().unwrap().fields.get(name).ok_or(PhiCError::new(PhiCErrorType::UnknownIdentifier, format!("Field '{}' not found", name))).cloned()
    }
    pub fn get_field_mut(&mut self,name: &'a str) -> Result<&mut PhiCField<'a>, PhiCError> {
        self.namespaces.last_mut().unwrap().fields.get_mut(name).ok_or(PhiCError::new(PhiCErrorType::UnknownIdentifier, format!("Field '{}' not found", name)))
    }
    pub fn get_method(&self,name: &'a str) -> Result<PhiCMethod<'a>, PhiCError> {
        self.namespaces.last().unwrap().methods.get(name).ok_or(PhiCError::new(PhiCErrorType::UnknownIdentifier, format!("Method '{}' not found", name))).cloned()
    }
    pub fn compile_function(&mut self,jit:&mut JITModule,mut func:PhiCFunction<'a>,context_type:PhiCContextType) -> Result<PhiCFunction<'a>, PhiCError> {
        let mut ctx = jit.make_context();
        let mut function_builder_ctx: FunctionBuilderContext = FunctionBuilderContext::new();
        let mut sig = Signature::new(jit.isa().default_call_conv());
        let symbol_table = PhiCSymbolTable::new();
        for param in func.parameters.iter() {
            sig.params.push(AbiParam::new(param.type_decl.raw()));
        }
        if let Some(return_type) = func.return_type.clone() {
            sig.returns.push(AbiParam::new(return_type.raw()));
        }
        ctx.func.signature = sig.clone();
        let func_id = jit
            .declare_function(&func.name, Linkage::Export, &sig)
            .unwrap();
        let mut function_builder = FunctionBuilder::new(&mut ctx.func, &mut function_builder_ctx);
        func.id = Some(func_id);
        let entry_block = function_builder.create_block();
        function_builder.append_block_params_for_function_params(entry_block);
        function_builder.switch_to_block(entry_block);
        let block_params = function_builder.block_params(entry_block).to_vec();
        let mut context = PhiCContext::new(func.name,context_type, symbol_table, func.return_type.clone());
        for (value, param) in block_params.iter().zip(func.parameters.iter()) {
            if let Some(default) = param.default.clone() {
                let default_value = default.compile_expr(self,jit,&mut context,&mut function_builder)?;
                if !param.type_decl.is(self,&mut function_builder,default_value.type_decl.clone()){
                    return Err(PhiCError::new(
                        PhiCErrorType::InvalidValue,
                        format!("Cannot assign value of type '{}' to parameter '{}' of type '{}'", default_value.type_decl.to_string(), param.name, param.type_decl.to_string())
                    ));
                }
            }
            let slot = function_builder.create_sized_stack_slot(StackSlotData::new(
                StackSlotKind::ExplicitSlot,
                param.type_decl.raw().bytes(),
                1,
            ));
            function_builder.ins().stack_store(*value,slot,0);
            context.symbols.insert_var(param.name,PhiCVar::new(param.type_decl.clone(), slot, PhiCVarType::Var(true)))?;
        }
        if !func.block.is_terminated() {
            if func.return_type.is_some(){
                return Err(PhiCTests::err_no_return(&mut context))
            }
            else {
                let return_stmt = PhiCStmt::Return(None);
                func.block.statements.push(return_stmt);
            }
        }
        println!("{:?}",func.block.statements);
        for stmt in func.block.statements.clone() {
            stmt.compile_stmt(self,jit,&mut context,&mut function_builder)?;
        }
        println!("{:?}",ctx.func.display().to_string());
        jit.define_function(func_id, &mut ctx).unwrap();
        jit.clear_context(&mut ctx);
        Ok(func)
    }

    pub fn compile_method(&mut self,jit:&mut JITModule,method:PhiCMethod<'a>,context_type:PhiCContextType) -> Result<(),PhiCError> {
        let class = self.get_class(method.type_);
        if let Ok(_) = class {
            let mut parameters = vec![PhiCParameter::new("this",PhiCType::Class(method.type_),false,None)];
            parameters.extend(method.func.parameters.clone());
            let func = PhiCFunction::new(method.func.name, parameters, method.func.return_type.clone(), method.func.block.clone());
            let func =  self.compile_function(jit,func,context_type.clone())?;
            let class = self.get_class_mut(method.type_)?;
            class.methods.insert(method.type_,func);
            return Ok(())
        }
        let field = self.get_field(method.type_);
        if let Ok(field) = field {
            let mut parameters = vec![PhiCParameter::new("this",PhiCType::Field(method.type_),false,None)];
            parameters.extend(method.func.parameters.clone());
            let func = PhiCFunction::new(method.func.name,parameters,method.func.return_type.clone(),method.func.block.clone());
            let func =  self.compile_function(jit,func,context_type.clone())?;
            return Ok(())
        }
        Err(PhiCError::new(PhiCErrorType::UnknownIdentifier,String::new()))
    }
    pub fn compile(&mut self,name: &'a str, members: Vec<PhiCNamespaceMember<'a>>) -> Result<PhiCOutput<'a>, PhiCError> {
        self.namespaces.push(PhiCNamespace::new(name));
        let mut jit = register_jit();
        for member in members {
            match member {
                PhiCNamespaceMember::Function(function) => {
                    let func = self.compile_function(&mut jit, function, PhiCContextType::Global)?;
                    self.namespaces.last_mut().unwrap().functions.insert(func.name, func);
                }
                PhiCNamespaceMember::Class(class) => {
                    self.namespaces.last_mut().unwrap().classes.insert(class.name,class);
                }
                PhiCNamespaceMember::Field(field_) => {
                    self.namespaces.last_mut().unwrap().fields.insert(field_.name,field_);
                }
                PhiCNamespaceMember::Method(method) => {
                    self.compile_method(&mut jit, method, PhiCContextType::Method)?;
                }
            }
        }
        jit.finalize_definitions().unwrap();
        Ok(PhiCOutput::new(self.namespaces.last().unwrap().clone(), jit))
    }
}