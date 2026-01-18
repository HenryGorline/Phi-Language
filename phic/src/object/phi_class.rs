use cranelift_object::ObjectModule;
use indexmap::IndexMap;
use crate::compiler::compiler::PhiCompiler;
use crate::error::phi_error::PhiErrorType;
use crate::object::phi_object::PhiObject;
use crate::object::phi_sized::PhiSized;
use crate::types::phi_type::PhiType;
use crate::error::phi_error::PhiError;

#[derive(Clone, Debug, PartialEq)]
pub struct PhiClass {
    pub name: String,
    pub generics: Vec<String>,
    pub object: PhiObject,
    pub traits: Vec<String>,
}
impl PhiClass {
    pub fn new(
        name:String,
        generics: Vec<String>,
        object: PhiObject,
        traits: Vec<String>
    ) -> PhiClass {
        PhiClass {
            name,
            generics,
            object,
            traits
        }
    }
    pub fn has_property(&self,property_name:String) -> Result<(),PhiError>{
        if !self.object.properties.iter().any(
            |x: &crate::sym::phi_parameter::PhiParameter| {
                *x.name == *property_name
            },
        ) {
            return Err(PhiError::new(
                format!(
                    "Class '{}' does not contain property '{}'",
                    self.name, property_name
                ),
                PhiErrorType::InvalidOperation,
            ));
        }
        Ok(())
    }
    pub fn get_property(&self,property_name:String) -> PhiType{
        self.object
            .properties
            .iter()
            .find(|x| *x.name == *property_name)
            .unwrap()
            .type_.clone()
    }
    pub fn pass_generics(&self,compiler:&mut PhiCompiler,module:&mut ObjectModule,type_args: Vec<PhiType>) -> PhiClass {
        if self.generics.len() == 0{
            return self.clone();
        }
        let mut generics = IndexMap::new();
        for (i, generic) in self.generics.iter().enumerate(){
            generics.insert(generic.clone(),type_args[i].clone());
        }
        let mut class = self.clone();
        class.object.pass_generics(generics.clone());
        class.object.implementation.setup(compiler,class.traits.clone(),module,class.name.clone(),type_args.clone());
        println!("{:?}",compiler.modules.last().unwrap().functions);
        let mangled_name = format!("{}<{}>",class.name,type_args.iter().map(|x| x.to_string()).collect::<Vec<String>>().join(","));
        compiler.modules.last_mut().unwrap().classes.insert(mangled_name, class.clone());
        class
    }
}
impl PhiSized for PhiClass {
    fn size(&self, compiler: &PhiCompiler) -> Result<u32, PhiError> {
        let mut total_size = 0;
        for property in self.object.properties.iter() {
            total_size += property.type_.size(compiler)?;
        }
        Ok(total_size)
    }
}