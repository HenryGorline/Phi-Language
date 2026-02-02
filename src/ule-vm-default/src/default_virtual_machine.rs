use cranelift::prelude::{Type, Value};
use ule_vm::ule_context::UleContext;
use ule_vm::ule_instructions::UleInstruction;
use ule_vm::ule_virtual_machine::{UleVirtualMachine};
use crate::default_context::DefaultContext;

pub struct DefaultVirtualMachine {

}
impl DefaultVirtualMachine {

}
impl UleVirtualMachine<Type,Value,DefaultContext,DefaultContext> for DefaultVirtualMachine{
    fn get_setup(&self) -> DefaultContext {
        todo!()
    }

    fn get_context(&self) -> DefaultContext {
        todo!()
    }

    fn get_instructions(&self) -> Vec<UleInstruction<Type, Value>> {
        todo!()
    }

    fn process_instruction(&mut self, output: &mut DefaultContext, context: &DefaultContext, instruction: &UleInstruction<Type, Value>) -> bool {
        todo!()
    }

    fn compile_instruction(&mut self, output: &mut DefaultContext, context: &DefaultContext, instruction: &UleInstruction<Type, Value>) {
        todo!()
    }
}