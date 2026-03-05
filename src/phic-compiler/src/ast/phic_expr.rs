use phic_ir::vm::{phic_instruction::{PhiCAccessOperands, PhiCInstruction, PhiCNewOperands, PhiCPushOperands}, phic_segment::PhiCSegment, types::phic_type::PhiCIRType};
use crate::ast::phic_ast_error::PhiCASTError;

#[derive(Clone,Debug,PartialEq)]
pub enum PhiCExpr<'a>{
    Bool(bool),
    Char(char),
    Float32(f32),
    Float64(f64),
    Int8(i64),
    Int16(i64),
    Int32(i64),
    Int64(i64),
    Qualifier(&'a str),
    RefQualifier(&'a str),
    DeRefQualifier(&'a str),
    SpanQualifier(Box<PhiCExpr<'a>>,&'a str),
    Call(&'a str,Vec<PhiCExpr<'a>>),
    CallVirtual(&'a str,&'a str,Vec<PhiCExpr<'a>>),
    ObjectQualifier(&'a str,&'a str),
    Instant(&'a str,Vec<PhiCExpr<'a>>),
    New(PhiCIRType<'a>),
    NewStore(Box<PhiCExpr<'a>>),
    NewArray(Vec<PhiCExpr<'a>>),
    NewSpan(Vec<PhiCExpr<'a>>),
    NewSlice(Vec<PhiCExpr<'a>>),
    Add(Box<PhiCExpr<'a>>,Box<PhiCExpr<'a>>),
    Sub(Box<PhiCExpr<'a>>,Box<PhiCExpr<'a>>),
    Mul(Box<PhiCExpr<'a>>,Box<PhiCExpr<'a>>),
    Div(Box<PhiCExpr<'a>>,Box<PhiCExpr<'a>>),
    Rem(Box<PhiCExpr<'a>>,Box<PhiCExpr<'a>>),

    Gt(Box<PhiCExpr<'a>>,Box<PhiCExpr<'a>>),
    Gte(Box<PhiCExpr<'a>>,Box<PhiCExpr<'a>>),
    Lt(Box<PhiCExpr<'a>>,Box<PhiCExpr<'a>>),
    Lte(Box<PhiCExpr<'a>>,Box<PhiCExpr<'a>>),
    Eq(Box<PhiCExpr<'a>>,Box<PhiCExpr<'a>>),
    Neq(Box<PhiCExpr<'a>>,Box<PhiCExpr<'a>>),

    And(Box<PhiCExpr<'a>>,Box<PhiCExpr<'a>>),
    Or(Box<PhiCExpr<'a>>,Box<PhiCExpr<'a>>),
    Xor(Box<PhiCExpr<'a>>,Box<PhiCExpr<'a>>),
    Shl(Box<PhiCExpr<'a>>,Box<PhiCExpr<'a>>),
    Shr(Box<PhiCExpr<'a>>,Box<PhiCExpr<'a>>),
    Not(Box<PhiCExpr<'a>>),
}
impl<'a> PhiCExpr<'a>{
    pub fn compile(&self,segment:&mut PhiCSegment<'a>) -> Result<(),PhiCASTError>{
        match self {
            PhiCExpr::Bool(b) => segment.instructions.push(PhiCInstruction::Push(PhiCPushOperands::Bool(*b))),
            PhiCExpr::Char(c) => segment.instructions.push(PhiCInstruction::Push(PhiCPushOperands::Char(*c))),
            PhiCExpr::Float32(f) => segment.instructions.push(PhiCInstruction::Push(PhiCPushOperands::Float32(*f))),
            PhiCExpr::Float64(f) => segment.instructions.push(PhiCInstruction::Push(PhiCPushOperands::Float64(*f))),
            PhiCExpr::Int8(i) => segment.instructions.push(PhiCInstruction::Push(PhiCPushOperands::Int8(*i as i8))),
            PhiCExpr::Int16(i) => segment.instructions.push(PhiCInstruction::Push(PhiCPushOperands::Int16(*i as i16))),
            PhiCExpr::Int32(i) => segment.instructions.push(PhiCInstruction::Push(PhiCPushOperands::Int32(*i as i32))),
            PhiCExpr::Int64(i) => segment.instructions.push(PhiCInstruction::Push(PhiCPushOperands::Int64(*i))),
            PhiCExpr::Qualifier(name) => segment.instructions.push(PhiCInstruction::Get(*name,PhiCAccessOperands::Load)),
            PhiCExpr::RefQualifier(name) => segment.instructions.push(PhiCInstruction::Get(*name,PhiCAccessOperands::Addr)),
            PhiCExpr::DeRefQualifier(name) => {
                segment.instructions.push(PhiCInstruction::Get(*name,PhiCAccessOperands::Load));
                segment.instructions.push(PhiCInstruction::LoadPtr);
            },
            PhiCExpr::SpanQualifier(expr,name) => {
                expr.compile(segment)?;
                segment.instructions.push(PhiCInstruction::Get(*name,PhiCAccessOperands::Load));
                segment.instructions.push(PhiCInstruction::LoadArray(PhiCAccessOperands::Load));
            }
            PhiCExpr::Call(name,args) => {
                for arg in args {
                    arg.compile(segment)?;
                }
                segment.instructions.push(PhiCInstruction::Call(*name));
            }
            PhiCExpr::CallVirtual(name,method,args) => {
                for arg in args {
                    arg.compile(segment)?;
                }
                segment.instructions.push(PhiCInstruction::Get(*name,PhiCAccessOperands::Load));
                segment.instructions.push(PhiCInstruction::CallVirtual(*method));
            }
            PhiCExpr::Instant(name,args) => {
                for arg in args {
                    arg.compile(segment)?;
                }
                segment.instructions.push(PhiCInstruction::Instant(*name));
            }
            PhiCExpr::ObjectQualifier(name, field) => {
                segment.instructions.push(PhiCInstruction::Get(*name,PhiCAccessOperands::Load));
                segment.instructions.push(PhiCInstruction::GetProperty(*field));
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