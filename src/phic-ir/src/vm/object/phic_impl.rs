use cranelift_jit::JITModule;
use indexmap::IndexMap;

use crate::vm::func::phic_parameter::PhiCIRParameter;
use crate::vm::object::phic_class::PhiCIRClass;
use crate::vm::phic_thread::PhiCThreadContext;
use crate::vm::{
    func::{phic_func::PhiCIRFunc, phic_property_decl::PhiCIRPropertyDecl},
    phic_instruction::{PhiCAccessOperands, PhiCInstruction, PhiCVarOperands},
    phic_segment::PhiCSegment,
    phic_vm::PhiCVM,
    phic_vm_error::PhiCVMError,
    types::phic_type::PhiCIRType,
};

#[derive(Clone, Debug, PartialEq)]
pub struct PhiCIRImpl {
    pub functions: IndexMap<String, PhiCIRFunc>,
    pub property_decls: IndexMap<String, PhiCIRPropertyDecl>,
}
impl PhiCIRImpl {
    pub fn new(
        functions: IndexMap<String, PhiCIRFunc>,
        property_decls: IndexMap<String, PhiCIRPropertyDecl>,
    ) -> Self {
        PhiCIRImpl {
            functions,
            property_decls,
        }
    }
    pub fn setup_constructor(
        &self,
        record: &PhiCIRClass,
        module: &mut PhiCVM,
        jit: &mut JITModule,
    ) -> Result<(), PhiCVMError> {
        let mut segment = PhiCSegment::new(vec![
            PhiCInstruction::Instant(record.name.to_string()),
            PhiCInstruction::Var(String::from("this"), PhiCVarOperands::Untyped(true)),
        ]);
        for property in &record.properties {
            segment.insert(PhiCInstruction::Get(
                property.0.to_string(),
                PhiCAccessOperands::Load,
            ));
            segment.insert(PhiCInstruction::SetObject(
                String::from("this"),
                property.0.to_string(),
            ));
        }
        segment.insert(PhiCInstruction::Get(
            String::from("this"),
            PhiCAccessOperands::Load,
        ));
        segment.insert(PhiCInstruction::Return);
        let constructor = PhiCIRFunc::new(
            record.name.to_string(),
            record
                .properties
                .iter()
                .map(|(name, property)| {
                    (
                        name.to_string(),
                        PhiCIRParameter::new(property.type_decl.clone(), false),
                    )
                })
                .collect(),
            vec![PhiCIRType::Class(record.name.to_string())],
            segment,
        );
        module.declare_function(
            jit,
            record.name.to_string(),
            constructor.parameters,
            constructor.return_types,
            constructor.segment,
            PhiCThreadContext::Class(record.name.to_string()),
        )?;
        Ok(())
    }
    pub fn setup_functions(
        &self,
        record: &PhiCIRClass,
        module: &mut PhiCVM,
        jit: &mut JITModule,
    ) -> Result<(), PhiCVMError> {
        for (name, func) in &self.functions {
            for (interface_name, interface_def) in module.peek_module()?.interfaces.clone() {
                if let Some(interface_func) = interface_def.functions.get(name) {
                    let class_func = &self.functions[name];
                    if class_func.parameters.len() != interface_func.parameters.len() {
                        return Err(PhiCVMError::InvalidState(format!(
                            "Method '{}' in class '{}' has {} parameters but interface '{}' expects {} parameters",
                            name, record.name, class_func.parameters.len(), interface_name, interface_func.parameters.len()
                        )));
                    }
                    for (param_name, class_param) in &class_func.parameters {
                        if let Some(interface_param) = interface_func.parameters.get(param_name) {
                            if class_param.type_decl != interface_param.type_decl {
                                return Err(PhiCVMError::InvalidState(format!(
                                    "Parameter '{}' in method '{}' has type {:?} but interface '{}' expects {:?}",
                                    param_name, name, class_param.type_decl, interface_name, interface_param.type_decl
                                )));
                            }
                        } else {
                            return Err(PhiCVMError::InvalidState(format!(
                                "Parameter '{}' not found in interface '{}' method '{}'",
                                param_name, interface_name, name
                            )));
                        }
                    }
                    if class_func.return_types.len() != interface_func.return_types.len() {
                        return Err(PhiCVMError::InvalidState(format!(
                            "Method '{}' in class '{}' has {} return types but interface '{}' expects {} return types",
                            name, record.name, class_func.return_types.len(), interface_name, interface_func.return_types.len()
                        )));
                    }
                    for (i, class_ret_type) in class_func.return_types.iter().enumerate() {
                        if class_ret_type != &interface_func.return_types[i] {
                            return Err(PhiCVMError::InvalidState(format!(
                                "Return type {} of method '{}' is {:?} but interface '{}' expects {:?}",
                                i, name, class_ret_type, interface_name, interface_func.return_types[i]
                            )));
                        }
                    }
                    break;
                }
            }
            let method_name = format!("{}.{}", record.name, name);
            let mut func = func.clone();
            func.name = method_name.clone();
            let mut new_params = IndexMap::new();
            new_params.insert(
                "this".to_string(),
                PhiCIRParameter::new(PhiCIRType::Class(record.name.to_string()), true),
            );
            new_params.extend(
                func.parameters
                    .iter()
                    .map(|(name, type_)| (name.to_string(), type_.clone())),
            );
            func.parameters = new_params;
            module.declare_function(
                jit,
                method_name,
                func.parameters,
                func.return_types,
                func.segment,
                PhiCThreadContext::Class(record.name.to_string()),
            )?;
        }
        Ok(())
    }
    pub fn setup(
        &self,
        record: &PhiCIRClass,
        module: &mut PhiCVM,
        jit: &mut JITModule,
    ) -> Result<(), PhiCVMError> {
        self.setup_functions(record, module, jit)?;
        self.setup_constructor(record, module, jit)?;
        for property in &self.property_decls {
            let getter_name = format!("{}.Get", property.0);
            let func = PhiCIRFunc::new(
                getter_name.clone(),
                IndexMap::from([(
                    "this".to_string(),
                    PhiCIRParameter::new(PhiCIRType::Class(record.name.to_string()), true),
                )]),
                vec![property.1.type_decl.clone()],
                property.1.getter.clone(),
            );
            module.declare_function(
                jit,
                getter_name,
                func.parameters,
                func.return_types,
                func.segment,
                PhiCThreadContext::Class(record.name.to_string()),
            )?;
            let setter_name = format!("{}.Set", property.0);
            let func = PhiCIRFunc::new(
                setter_name.clone(),
                IndexMap::from([
                    (
                        "this".to_string(),
                        PhiCIRParameter::new(PhiCIRType::Class(record.name.to_string()), true),
                    ),
                    (
                        "value".to_string(),
                        PhiCIRParameter::new(property.1.type_decl.clone(), false),
                    ),
                ]),
                vec![PhiCIRType::Void],
                property.1.setter.clone(),
            );
            module.declare_function(
                jit,
                setter_name,
                func.parameters,
                func.return_types,
                func.segment,
                PhiCThreadContext::Class(record.name.to_string()),
            )?;
        }
        self.validate_interface_implementations(record, module)?;
        Ok(())
    }
    
    pub fn validate_interface_implementations(
        &self,
        record: &PhiCIRClass,
        module: &PhiCVM,
    ) -> Result<(), PhiCVMError> {
        for (interface_name, interface_def) in &module.peek_module()?.interfaces {
            let mut implemented_methods = 0;
            let required_methods = interface_def.functions.len();
            
            for (method_name, _) in &interface_def.functions {
                if let Some(class_func) = self.functions.get(method_name) {
                    implemented_methods += 1;
                }
            }
            
            if implemented_methods > 0 && implemented_methods < required_methods {
                return Err(PhiCVMError::InvalidState(format!(
                    "Class '{}' partially implements interface '{}': Only {} of {} methods implemented",
                    record.name, interface_name, implemented_methods, required_methods
                )));
            }
        }
        Ok(())
    }

}
