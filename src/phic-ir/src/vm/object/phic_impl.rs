use cranelift_jit::JITModule;
use indexmap::IndexMap;

use crate::vm::func::phic_parameter::PhiCIRParameter;
use crate::vm::phic_thread::PhiCThreadContext;
use crate::vm::{
    func::{phic_func::PhiCIRFunc, phic_property_decl::PhiCIRPropertyDecl},
    phic_instruction::{PhiCAccessOperands, PhiCInstruction, PhiCVarOperands},
    phic_segment::PhiCSegment,
    phic_vm::PhiCVM,
    phic_vm_error::PhiCVMError,
    types::phic_type::PhiCIRType,
};
use crate::vm::object::phic_class::PhiCIRClass;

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
    pub fn setup(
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
            segment.insert(PhiCInstruction::SetObject(String::from("this"),property.0.to_string()));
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
                .map(|(name, property)| (name.to_string(), PhiCIRParameter::new(property.type_decl.clone(), false)))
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
        for property in &self.property_decls {
            let getter_name = format!("{}.Get", property.0);
            let func = PhiCIRFunc::new(
                getter_name.clone(),
                IndexMap::from([("this".to_string(), PhiCIRParameter::new(PhiCIRType::Class(record.name.to_string()), true))    ]),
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
                    ("this".to_string(), PhiCIRParameter::new(PhiCIRType::Class(record.name.to_string()), true)),
                    ("value".to_string(), PhiCIRParameter::new(property.1.type_decl.clone(), false)),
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
        for (name, func) in &self.functions {
            let method_name = format!("{}.{}", record.name, name);
            let mut func = func.clone();
            func.name = method_name.clone();
            let mut new_params = IndexMap::new();
            new_params.insert("this".to_string(), PhiCIRParameter::new(PhiCIRType::Class(record.name.to_string()), true));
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
            println!("{:?}", module.modules.last().unwrap().functions);
        }
        Ok(())
    }
}
