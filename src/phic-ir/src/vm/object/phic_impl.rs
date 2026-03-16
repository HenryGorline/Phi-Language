use cranelift_jit::JITModule;
use indexmap::IndexMap;

use crate::vm::object::phic_access::PhiCAccess;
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
    pub functions: IndexMap<String, (PhiCAccess, PhiCIRFunc)>,
    pub property_decls: IndexMap<String, (PhiCAccess, PhiCIRPropertyDecl)>,
}
impl PhiCIRImpl {
    pub fn new(
        functions: IndexMap<String, (PhiCAccess, PhiCIRFunc)>,
        property_decls: IndexMap<String, (PhiCAccess, PhiCIRPropertyDecl)>,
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
            PhiCInstruction::Var(record.name.to_string(), PhiCVarOperands::Untyped(false)),
        ]);
        for property in &record.properties {
            segment.insert(PhiCInstruction::Get(
                property.0.to_string(),
                PhiCAccessOperands::Load,
            ));
            segment.insert(PhiCInstruction::Get(
                record.name.to_string(),
                PhiCAccessOperands::Load,
            ));
            segment.insert(PhiCInstruction::SetProperty(property.0.to_string()));
        }
        segment.insert(PhiCInstruction::Get(
            record.name.to_string(),
            PhiCAccessOperands::Load,
        ));
        segment.insert(PhiCInstruction::Return);
        let constructor = PhiCIRFunc::new(
            record.name.to_string(),
            record
                .properties
                .iter()
                .map(|(name, property)| (name.to_string(), property.1.clone()))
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
                IndexMap::from([("this".to_string(), PhiCIRType::Class(record.name.to_string()))]),
                vec![property.1.1.type_decl.clone()],
                property.1.1.getter.clone(),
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
                    ("this".to_string(), PhiCIRType::Class(record.name.to_string())),
                    ("value".to_string(), property.1.1.type_decl.clone()),
                ]),
                vec![PhiCIRType::Void],
                property.1.1.setter.clone(),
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
            func.1.name = method_name.clone();
            let mut new_params = IndexMap::new();
            new_params.insert("this".to_string(), PhiCIRType::Class(record.name.to_string()));
            new_params.extend(
                func.1.parameters
                    .iter()
                    .map(|(name, type_)| (name.to_string(), type_.clone())),
            );
            func.1.parameters = new_params;
            module.declare_function(
                jit,
                method_name,
                func.1.parameters,
                func.1.return_types,
                func.1.segment,
                PhiCThreadContext::Class(record.name.to_string()),
            )?;
            println!("{:?}", module.modules.last().unwrap().functions);
        }
        Ok(())
    }
}
