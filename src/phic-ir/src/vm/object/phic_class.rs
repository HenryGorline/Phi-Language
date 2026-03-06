use cranelift_jit::JITModule;
use indexmap::IndexMap;

use crate::vm::object::phic_record::PhiCIRRecord;
use crate::vm::{
    func::{phic_func::PhiCIRFunc, phic_property_decl::PhiCIRPropertyDecl},
    phic_instruction::{PhiCAccessOperands, PhiCInstruction, PhiCVarOperands},
    phic_segment::PhiCSegment,
    phic_vm::PhiCVM,
    phic_vm_error::PhiCVMError,
    types::phic_type::PhiCIRType,
};

#[derive(Clone, Debug, PartialEq)]
pub struct PhiCIRClass {
    pub functions: IndexMap<String, PhiCIRFunc>,
    pub property_decls: IndexMap<String, PhiCIRPropertyDecl>,
}
impl PhiCIRClass {
    pub fn new(
        functions: IndexMap<String, PhiCIRFunc>,
        property_decls: IndexMap<String, PhiCIRPropertyDecl>,
    ) -> Self {
        PhiCIRClass {
            functions,
            property_decls,
        }
    }
    pub fn setup(
        &self,
        record: &PhiCIRRecord,
        module: &mut PhiCVM,
        jit: &mut JITModule,
    ) -> Result<(), PhiCVMError> {
        let mut segment = PhiCSegment::new(vec![
            PhiCInstruction::Instant(record.name.clone()),
            PhiCInstruction::Var(record.name.clone(), PhiCVarOperands::Untyped(false)),
        ]);
        for property in &record.properties {
            segment.insert(PhiCInstruction::Get(
                property.0.clone(),
                PhiCAccessOperands::Load,
            ));
            segment.insert(PhiCInstruction::Get(
                record.name.clone(),
                PhiCAccessOperands::Load,
            ));
            segment.insert(PhiCInstruction::SetProperty(property.0.clone()));
        }
        segment.insert(PhiCInstruction::Get(
            record.name.clone(),
            PhiCAccessOperands::Load,
        ));
        segment.insert(PhiCInstruction::Return);
        let constructor = PhiCIRFunc::new(
            record.name.clone(),
            record.properties.clone(),
            vec![PhiCIRType::Class(record.name.clone())],
            segment,
        );
        module.declare_function(
            jit,
            record.name.clone(),
            constructor.parameters,
            constructor.return_types,
            constructor.segment,
        )?;
        for property in &self.property_decls {
            let getter_name = format!("{}.Get", property.0);
            let func = PhiCIRFunc::new(
                getter_name.clone(),
                IndexMap::from([(String::from("this"), PhiCIRType::Class(record.name.clone()))]),
                vec![property.1.type_decl.clone()],
                property.1.getter.clone(),
            );
            module.declare_function(
                jit,
                getter_name,
                func.parameters,
                func.return_types,
                func.segment,
            )?;
            let setter_name = format!("{}.Set", property.0);
            let func = PhiCIRFunc::new(
                setter_name.clone(),
                IndexMap::from([
                    (String::from("this"), PhiCIRType::Class(record.name.clone())),
                    (String::from("value"), property.1.type_decl.clone()),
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
            )?;
        }
        for (name, func) in &self.functions {
            let method_name = format!("{}.{}", record.name, name);
            let mut func = func.clone();
            func.name = method_name.clone();
            let mut new_params = IndexMap::new();
            new_params.insert(String::from("this"), PhiCIRType::Class(record.name.clone()));
            new_params.extend(
                func.parameters
                    .iter()
                    .map(|(name, type_)| (name.clone(), type_.clone())),
            );
            func.parameters = new_params;
            module.declare_function(
                jit,
                method_name,
                func.parameters,
                func.return_types,
                func.segment,
            )?;
            println!("{:?}", module.modules.last().unwrap().functions);
        }
        Ok(())
    }
}
