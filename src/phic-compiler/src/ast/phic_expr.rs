use phic_ir::vm::{phic_instruction::{PhiCAccessOperands, PhiCCallOperands, PhiCInstruction, PhiCNewOperands, PhiCPushOperands}, phic_segment::PhiCSegment, types::phic_type::PhiCIRType};
use crate::ast::phic_ast_error::PhiCASTError;

#[derive(Clone,Debug,PartialEq)]
pub enum PhiCExpr{
    Bool(bool),
    Char(char),
    Float32(f32),
    Float64(f64),
    Int8(i64),
    Int16(i64),
    Int32(i64),
    Int64(i64),
    Qualifier(String),
    RefQualifier(String),
    DeRefQualifier(String),
    SpanQualifier(Box<PhiCExpr>,String),
    Call(String,Vec<PhiCExpr>),
    ExternCall(String,Vec<PhiCExpr>),
    CallVirtual(String,String,Vec<PhiCExpr>),
    ObjectQualifier(String,String),
    Instant(String,Vec<PhiCExpr>),
    New(PhiCIRType),
    NewStore(Box<PhiCExpr>),
    NewArray(Vec<PhiCExpr>),
    NewSpan(Vec<PhiCExpr>),
    NewSlice(Vec<PhiCExpr>),
    Add(Box<PhiCExpr>,Box<PhiCExpr>),
    Sub(Box<PhiCExpr>,Box<PhiCExpr>),
    Mul(Box<PhiCExpr>,Box<PhiCExpr>),
    Div(Box<PhiCExpr>,Box<PhiCExpr>),
    Rem(Box<PhiCExpr>,Box<PhiCExpr>),

    Gt(Box<PhiCExpr>,Box<PhiCExpr>),
    Gte(Box<PhiCExpr>,Box<PhiCExpr>),
    Lt(Box<PhiCExpr>,Box<PhiCExpr>),
    Lte(Box<PhiCExpr>,Box<PhiCExpr>),
    Eq(Box<PhiCExpr>,Box<PhiCExpr>),
    Neq(Box<PhiCExpr>,Box<PhiCExpr>),

    And(Box<PhiCExpr>,Box<PhiCExpr>),
    Or(Box<PhiCExpr>,Box<PhiCExpr>),
    Xor(Box<PhiCExpr>,Box<PhiCExpr>),
    Shl(Box<PhiCExpr>,Box<PhiCExpr>),
    Shr(Box<PhiCExpr>,Box<PhiCExpr>),
    Not(Box<PhiCExpr>),
}
impl PhiCExpr{
    pub fn compile(&self,segment:&mut PhiCSegment) -> Result<(),PhiCASTError>{
        match self {
            PhiCExpr::Bool(b) => segment.instructions.push(PhiCInstruction::Push(PhiCPushOperands::Bool(*b))),
            PhiCExpr::Char(c) => segment.instructions.push(PhiCInstruction::Push(PhiCPushOperands::Char(*c))),
            PhiCExpr::Float32(f) => segment.instructions.push(PhiCInstruction::Push(PhiCPushOperands::Float32(*f))),
            PhiCExpr::Float64(f) => segment.instructions.push(PhiCInstruction::Push(PhiCPushOperands::Float64(*f))),
            PhiCExpr::Int8(i) => segment.instructions.push(PhiCInstruction::Push(PhiCPushOperands::Int8(*i as i8))),
            PhiCExpr::Int16(i) => segment.instructions.push(PhiCInstruction::Push(PhiCPushOperands::Int16(*i as i16))),
            PhiCExpr::Int32(i) => segment.instructions.push(PhiCInstruction::Push(PhiCPushOperands::Int32(*i as i32))),
            PhiCExpr::Int64(i) => segment.instructions.push(PhiCInstruction::Push(PhiCPushOperands::Int64(*i))),
            PhiCExpr::Qualifier(name) => segment.instructions.push(PhiCInstruction::Get(name.clone(),PhiCAccessOperands::Load)),
            PhiCExpr::RefQualifier(name) => segment.instructions.push(PhiCInstruction::Get(name.clone(),PhiCAccessOperands::Addr)),
            PhiCExpr::DeRefQualifier(name) => {
                segment.instructions.push(PhiCInstruction::Get(name.clone(),PhiCAccessOperands::Load));
                segment.instructions.push(PhiCInstruction::LoadPtr);
            },
            PhiCExpr::SpanQualifier(expr,name) => {
                expr.compile(segment)?;
                segment.instructions.push(PhiCInstruction::Get(name.clone(),PhiCAccessOperands::Load));
                segment.instructions.push(PhiCInstruction::LoadArray(PhiCAccessOperands::Load));
            }
            PhiCExpr::Call(name,args) => {
                for arg in args {
                    arg.compile(segment)?;
                }
                segment.instructions.push(PhiCInstruction::Call(name.clone(),PhiCCallOperands::Default));
            }
            PhiCExpr::ExternCall(name,args) => {
                for arg in args {
                    arg.compile(segment)?;
                }
                segment.instructions.push(PhiCInstruction::Call(name.clone(),PhiCCallOperands::Extern));
            }
            PhiCExpr::CallVirtual(name,method,args) => {
                for arg in args {
                    arg.compile(segment)?;
                }
                segment.instructions.push(PhiCInstruction::Get(name.clone(),PhiCAccessOperands::Load));
                segment.instructions.push(PhiCInstruction::CallVirtual(method.clone()));
            }
            PhiCExpr::Instant(name,args) => {
                for arg in args {
                    arg.compile(segment)?;
                }
                segment.instructions.push(PhiCInstruction::Instant(name.clone()));
            }
            PhiCExpr::ObjectQualifier(name, field) => {
                segment.instructions.push(PhiCInstruction::Get(name.clone(),PhiCAccessOperands::Load));
                segment.instructions.push(PhiCInstruction::GetProperty(field.clone()));
            }
            PhiCExpr::New(type_decl) => {
                segment.instructions.push(PhiCInstruction::New(PhiCNewOperands::Typed(type_decl.clone(),1)));
            }
            PhiCExpr::NewStore(expr) => {
                expr.compile(segment)?;
                segment.instructions.push(PhiCInstruction::New(PhiCNewOperands::Single));
            }
            PhiCExpr::NewArray(expr) => {
                for arg in expr {
                    arg.compile(segment)?;
                }
                segment.instructions.push(PhiCInstruction::New(PhiCNewOperands::Array));
            }
            PhiCExpr::NewSpan(expr) => {
                for arg in expr {
                    arg.compile(segment)?;
                }
                segment.instructions.push(PhiCInstruction::New(PhiCNewOperands::Span));
            }
            PhiCExpr::NewSlice(expr) => {
                for arg in expr {
                    arg.compile(segment)?;
                }
                segment.instructions.push(PhiCInstruction::New(PhiCNewOperands::Slice));
            }
            PhiCExpr::Add(left,right) => {
                right.compile(segment)?;
                left.compile(segment)?;
                segment.instructions.push(PhiCInstruction::Add);
            }
            PhiCExpr::Sub(left,right) => {
                right.compile(segment)?;
                left.compile(segment)?;
                segment.instructions.push(PhiCInstruction::Sub);
            }
            PhiCExpr::Mul(left,right) => {
                right.compile(segment)?;
                left.compile(segment)?;
                segment.instructions.push(PhiCInstruction::Mul);
            }
            PhiCExpr::Div(left,right) => {
                right.compile(segment)?;
                left.compile(segment)?;
                segment.instructions.push(PhiCInstruction::Div);
            }
            PhiCExpr::Rem(left,right) => {
                right.compile(segment)?;
                left.compile(segment)?;
                segment.instructions.push(PhiCInstruction::Rem);
            }
            PhiCExpr::Gt(left,right) => {
                right.compile(segment)?;
                left.compile(segment)?;
                segment.instructions.push(PhiCInstruction::Gt);
            }
            PhiCExpr::Gte(left,right) => {
                right.compile(segment)?;
                left.compile(segment)?;
                segment.instructions.push(PhiCInstruction::Gte);
            }
            PhiCExpr::Lt(left,right) => {
                right.compile(segment)?;
                left.compile(segment)?;
                segment.instructions.push(PhiCInstruction::Lt);
            }
            PhiCExpr::Lte(left,right) => {
                right.compile(segment)?;
                left.compile(segment)?;
                segment.instructions.push(PhiCInstruction::Lte);
            }
            PhiCExpr::Eq(left,right) => {
                right.compile(segment)?;
                left.compile(segment)?;
                segment.instructions.push(PhiCInstruction::Eq);
            }
            PhiCExpr::Neq(left,right) => {
                right.compile(segment)?;
                left.compile(segment)?;
                segment.instructions.push(PhiCInstruction::Neq);
            }
            PhiCExpr::And(left,right) => {
                right.compile(segment)?;
                left.compile(segment)?;
                segment.instructions.push(PhiCInstruction::And);
            }
            PhiCExpr::Or(left,right) => {
                right.compile(segment)?;
                left.compile(segment)?;
                segment.instructions.push(PhiCInstruction::Or);
            }
            PhiCExpr::Xor(left,right) => {
                right.compile(segment)?;
                left.compile(segment)?;
                segment.instructions.push(PhiCInstruction::Xor);
            }
            PhiCExpr::Shl(left,right) => {
                right.compile(segment)?;
                left.compile(segment)?;
                segment.instructions.push(PhiCInstruction::Shl);
            }
            PhiCExpr::Shr(left,right) => {
                right.compile(segment)?;
                left.compile(segment)?;
                segment.instructions.push(PhiCInstruction::Shr);
            }
            PhiCExpr::Not(value) => {
                value.compile(segment)?;
                segment.instructions.push(PhiCInstruction::Not);
            }
        }
        Ok(())
    }
}