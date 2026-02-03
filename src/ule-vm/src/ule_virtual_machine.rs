use std::fmt::Debug;
use crate::ule_context::UleContext;
use crate::ule_instructions::UleInstruction;

pub trait UleVirtualMachine<Type,Value,Context:UleContext,Error : Debug,Output>{
    fn get_setup(&self) -> Output;
    fn get_context(&self) -> Context;
    fn get_instructions(&self)-> Vec<UleInstruction<Type,Value>>;
    fn execute(&mut self) -> Output{
        let mut pc = 0;
        let mut output = self.get_setup();
        let context = self.get_context();
        while pc < self.get_instructions().len(){
            let instruction = &self.get_instructions()[pc];
            match instruction{
                UleInstruction::Nop=> {
                    continue;
                }
                UleInstruction::Stop => {
                    break;
                }
                _ =>{
                    self.execute_instruction(&mut output,&context,instruction);
                }
            }
            pc = pc + 1;
        }
        output
    }

    fn execute_instruction(&mut self,output:&mut Output,context:&Context,instruction: &UleInstruction<Type,Value>){
        match self.process_instruction(output, context, instruction){
            Err(e) =>{
                eprintln!()
            }
            _ =>{

            }
        }
        self.compile_instruction(output, context, instruction);
    }
    fn process_instruction(&mut self,output:&mut Output,context:&Context,instruction:&UleInstruction<Type,Value>) -> Result<(),Error>;
    fn compile_instruction(&mut self,output:&mut Output,context:&Context,instruction: &UleInstruction<Type,Value>);
}
