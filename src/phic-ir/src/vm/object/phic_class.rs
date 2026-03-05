use cranelift_jit::JITModule;
use indexmap::IndexMap;

use crate::vm::{
    func::phic_func::PhiCIRFunc,
    phic_instruction::{PhiCAccessOperands, PhiCInstruction, PhiCVarOperands}, phic_segment::PhiCSegment, phic_vm::PhiCVM,
    phic_vm_error::PhiCVMError, types::phic_type::PhiCIRType,
};
use crate::vm::object::phic_record::PhiCIRRecord;

#[derive(Clone, Debug, PartialEq)]
pub struct PhiCIRClass<'a> {
    pub functions: IndexMap<&'a str, PhiCIRFunc<'a>>,
}
impl<'a> PhiCIRClass<'a> {
    pub fn new(functions: IndexMap<&'a str, PhiCIRFunc<'a>>) -> Self {
        PhiCIRClass { functions }
    }
    pub fn setup(
        &self,
        record: &PhiCIRRecord<'a>,
        module: &mut PhiCVM<'a>,
        jit: &mut JITModule,
    ) -> Result<(), PhiCVMError> {
        let mut segment = PhiCSegment::new(vec![PhiCInstruction::Instant(record.name), PhiCInstruction::Var(record.name,PhiCVarOperands::Untyped(false))]);
        for property in &record.properties {
            segment.insert(PhiCInstruction::Get(property.0, PhiCAccessOperands::Load));
            segment.insert(PhiCInstruction::Get(record.name, PhiCAccessOperands::Load));
            segment.insert(PhiCInstruction::SetProperty(property.0));
        }
        segment.insert(PhiCInstruction::Get(record.name, PhiCAccessOperands::Load));
        segment.insert(PhiCInstruction::Return);
        let constructor = PhiCIRFunc::new(
            record.name,
            record.properties.clone(),
            vec![PhiCIRType::Class(record.name)],
            segment,
        );
        module.declare_function(jit, record.name, constructor.parameters, constructor.return_types, constructor.segment)?;
        for (name, func) in &self.functions {
            let method_name = format!("{}.{}", record.name, name);
            let method_name: &str = unsafe { std::mem::transmute::<&str, &'a str>(method_name.as_str()) };
            println!("{}", method_name);
            let mut func = func.clone();
            func.name = method_name;
            let mut new_params = IndexMap::new();
            new_params.insert("this", PhiCIRType::Class(record.name));
            new_params.extend(
                func.parameters
                    .iter()
                    .map(|(name, type_)| (*name, type_.clone())),
            );
            func.parameters = new_params;
            module.declare_function(jit, method_name, func.parameters, func.return_types, func.segment)?;
            println!("{:?}",module.modules.last().unwrap().functions);
        }
        Ok(())
    }
}
