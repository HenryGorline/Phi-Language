use indexmap::IndexMap;
use phic::core::ast::phic_block::PhiCBlock;
use phic::core::ast::phic_expr::{PhiCArrayExpr, PhiCBinaryExpr, PhiCCallableExpr, PhiCExpr, PhiCLiteralExpr, PhiCQualifierExpr};
use phic::core::ast::phic_parameter::PhiCParameter;
use phic::core::ast::phic_stmt::{PhiCInitClause, PhiCStmt};
use phic::core::function::phic_function::PhiCFunction;
use phic::core::namespace::phic_module::{PhiCMember, PhiCRoot};
use phic::core::value::phic_type::PhiCType;
use crate::grammar::phic_lexer::PhiCLexer;
use crate::grammar::phic_parse_error::PhiCParseError;
use crate::grammar::phic_token::{PhiCToken, PhiCTokenType};

#[derive(Clone, Debug, PartialEq)]
pub struct PhiCParser<'a> {
    pub tokens: Vec<PhiCToken<'a>>,
    pub position: usize,
}
impl<'a> PhiCParser<'a> {
    pub fn new(name: &'a str) -> PhiCParser<'a> {
        let mut lexer = PhiCLexer::new(name);
        PhiCParser {
            tokens: lexer.tokenize(),
            position: 0,
        }
    }
    pub fn consume(
        &mut self,
        expected_type: PhiCTokenType,
    ) -> Result<PhiCToken<'a>, PhiCParseError> {
        if self.position >= self.tokens.len() {
            return Err(PhiCParseError::UnexpectedToken(format!(
                "Expected {:?} but reached end of input",
                expected_type
            )));
        }

        let current_token = &self.tokens[self.position];
        if current_token.token_type == expected_type {
            let token = current_token.clone();
            self.position += 1;
            Ok(token)
        } else {
            Err(PhiCParseError::UnexpectedToken(format!(
                "Expected {:?}, found {:?}",
                expected_type, current_token.token_type
            )))
        }
    }
    pub fn optional_consume(
        &mut self,
        expected_type: PhiCTokenType,
    ) -> Result<Option<PhiCToken<'a>>, PhiCParseError> {
        if self.position >= self.tokens.len() {
            return Err(PhiCParseError::UnexpectedToken(format!(
                "Expected {:?} but reached end of input",
                expected_type
            )));
        }
        let current_token = &self.tokens[self.position];
        if current_token.token_type == expected_type {
            let token = current_token.clone();
            self.position += 1;
            Ok(Some(token))
        } else {
            Ok(None)
        }
    }
    pub fn parse_module(&mut self) -> Result<PhiCRoot<'a>, PhiCParseError> {
        self.consume(PhiCTokenType::Module)?;
        let identifier = self.consume(PhiCTokenType::Identifier)?;
        self.consume(PhiCTokenType::Semicolon)?;
        let mut members = vec![];
        while self.position < self.tokens.len() {
            let member = self.parse_member()?;
            members.push(member);
        }
        Ok(PhiCRoot::new(identifier.value.unwrap(), members))
    }
    pub fn parse_member(&mut self) -> Result<PhiCMember<'a>, PhiCParseError> {
        if let Ok(func) = self.parse_function() {
            Ok(PhiCMember::Function(func))
        } else {
            Err(PhiCParseError::UnexpectedToken(
                "Expected function definition".to_string(),
            ))
        }
    }
    pub fn parse_function(&mut self) -> Result<PhiCFunction<'a>, PhiCParseError> {
        self.consume(PhiCTokenType::Fun)?;
        let identifier = self.consume(PhiCTokenType::Identifier)?;
        self.consume(PhiCTokenType::OpenParen)?;
        let mut parameters = Vec::new();
        while self.position < self.tokens.len()
            && self.tokens[self.position].token_type != PhiCTokenType::CloseParen
        {
            let identifier = self.consume(PhiCTokenType::Identifier)?;
            let type_decl = self.parse_type_qualifier()?;
            parameters.push(PhiCParameter::new(identifier.value.unwrap(),type_decl,false,None));
            if self.position < self.tokens.len()
                && self.tokens[self.position].token_type == PhiCTokenType::Comma
            {
                self.consume(PhiCTokenType::Comma)?;
            }
        }
        self.consume(PhiCTokenType::CloseParen)?;
        let mut return_type = None;
        if let Ok(type_) = self.parse_type_qualifier() {
            return_type = Some(type_);
        }
        let statements = self.parse_block()?;
        Ok(PhiCFunction::new(
            identifier.value.unwrap(),
            parameters,
            return_type,
            statements,
        ))
    }
    pub fn parse_type_qualifier(&mut self) -> Result<PhiCType<'a>, PhiCParseError> {
        self.consume(PhiCTokenType::Colon)?;
        self.parse_type()
    }
    pub fn parse_type(&mut self) -> Result<PhiCType<'a>, PhiCParseError> {
        let token = &self.tokens[self.position];
        match token.token_type {
            PhiCTokenType::Bool => {
                self.consume(PhiCTokenType::Bool)?;
                Ok(PhiCType::Bool)
            }
            PhiCTokenType::Char => {
                self.consume(PhiCTokenType::Char)?;
                Ok(PhiCType::Char)
            }
            PhiCTokenType::Float32 => {
                self.consume(PhiCTokenType::Float32)?;
                Ok(PhiCType::Float32)
            }
            PhiCTokenType::Float64 => {
                self.consume(PhiCTokenType::Float64)?;
                Ok(PhiCType::Float64)
            }
            PhiCTokenType::Int8 => {
                self.consume(PhiCTokenType::Int8)?;
                Ok(PhiCType::Int8)
            }
            PhiCTokenType::Int16 => {
                self.consume(PhiCTokenType::Int16)?;
                Ok(PhiCType::Int16)
            }
            PhiCTokenType::Int32 => {
                self.consume(PhiCTokenType::Int32)?;
                Ok(PhiCType::Int32)
            }
            PhiCTokenType::Int64 => {
                self.consume(PhiCTokenType::Int64)?;
                Ok(PhiCType::Int64)
            }
            PhiCTokenType::Ref => {
                self.consume(PhiCTokenType::Ref)?;
                let inner_type = self.parse_type()?;
                Ok(PhiCType::Ref(Box::new(inner_type)))
            }
            PhiCTokenType::OpenSquare => {
                self.consume(PhiCTokenType::OpenSquare)?;
                self.consume(PhiCTokenType::CloseSquare)?;
                let inner_type = self.parse_type()?;
                Ok(PhiCType::Array(Box::new(inner_type)))
            }
            _ => Err(PhiCParseError::UnexpectedToken(format!(
                "Expected type, found {:?}",
                token.token_type
            ))),
        }
    }
    pub fn parse_block(&mut self) -> Result<PhiCBlock<'a>, PhiCParseError> {
        self.consume(PhiCTokenType::OpenBrace)?;
        let mut statements = Vec::new();
        while self.position < self.tokens.len()
            && self.tokens[self.position].token_type != PhiCTokenType::CloseBrace
        {
            statements.push(self.parse_statement()?);
        }
        self.consume(PhiCTokenType::CloseBrace)?;
        Ok(PhiCBlock::new(statements))
    }
    pub fn parse_statement(&mut self) -> Result<PhiCStmt<'a>, PhiCParseError> {
        if let Ok(token) = self.parse_symbol_statement() {
            Ok(token)
        } else if let Ok(token) = self.parse_return_statement() {
            Ok(token)
        } else if let Ok(token) = self.parse_if_statement() {
            Ok(token)
        } else if let Ok(token) = self.parse_for_statement() {
            Ok(token)
        } else {
            Err(PhiCParseError::UnexpectedToken(format!(
                "Expected statement, found end of input"
            )))
        }
    }
    pub fn parse_symbol_statement(&mut self) -> Result<PhiCStmt<'a>, PhiCParseError> {
        if let Ok(token) = self.parse_var_statement() {
            Ok(token)
        } else if let Ok(token) = self.parse_val_statement() {
            Ok(token)
        } else if let Ok(token) = self.parse_ref_assign_statement() {
            Ok(token)
        } else if let Ok(token) = self.parse_assign_statement() {
            Ok(token)
        } else {
            Err(PhiCParseError::UnexpectedToken(format!(
                "Expected statement, found end of input"
            )))
        }
    }
    pub fn parse_var_statement(&mut self) -> Result<PhiCStmt<'a>, PhiCParseError> {
        self.consume(PhiCTokenType::Var)?;
        let identifier = self.consume(PhiCTokenType::Identifier)?;
        let assignment = self.parse_assignment()?;
        self.consume(PhiCTokenType::Semicolon)?;
        Ok(PhiCStmt::Var(identifier.value.unwrap(), assignment))
    }
    pub fn parse_val_statement(&mut self) -> Result<PhiCStmt<'a>, PhiCParseError> {
        self.consume(PhiCTokenType::Val)?;
        let identifier = self.consume(PhiCTokenType::Identifier)?;
        let type_decl = self.parse_type_qualifier()?;
        let mut assignment = None;
        if let Ok(assign) = self.parse_assignment(){
            assignment = Some(assign)
        }
        self.consume(PhiCTokenType::Semicolon)?;
        Ok(PhiCStmt::Val(identifier.value.unwrap(),type_decl, assignment))
    }
    pub fn parse_array_assign_statement(&mut self) -> Result<PhiCStmt<'a>, PhiCParseError> {
        let array = self.parse_expression()?;
        self.consume(PhiCTokenType::OpenSquare)?;
        let expr = self.parse_expression()?;
        self.consume(PhiCTokenType::CloseSquare)?;
        let assignment = self.parse_assignment()?;
        self.consume(PhiCTokenType::Semicolon)?;
        Ok(PhiCStmt::ArrayAssign(
            array,
            expr,
            assignment,
        ))
    }
    pub fn parse_ref_assign_statement(&mut self) -> Result<PhiCStmt<'a>, PhiCParseError> {
        self.consume(PhiCTokenType::Ref)?;
        let identifier = self.consume(PhiCTokenType::Identifier)?;
        let assignment = self.parse_assignment()?;
        self.consume(PhiCTokenType::Semicolon)?;
        Ok(PhiCStmt::RefAssign(identifier.value.unwrap(), assignment))
    }
    pub fn parse_assign_statement(&mut self) -> Result<PhiCStmt<'a>, PhiCParseError> {
        let identifier = self.consume(PhiCTokenType::Identifier)?;
        let assignment = self.parse_assignment()?;
        self.consume(PhiCTokenType::Semicolon)?;
        Ok(PhiCStmt::Assign(identifier.value.unwrap(), assignment))
    }
    pub fn parse_assignment(&mut self) -> Result<PhiCExpr<'a>, PhiCParseError> {
        self.consume(PhiCTokenType::Assign)?;
        self.parse_expression()
    }
    pub fn parse_return_statement(&mut self) -> Result<PhiCStmt<'a>, PhiCParseError> {
        self.consume(PhiCTokenType::Return)?;
        let expr = self.parse_expression()?;
        self.consume(PhiCTokenType::Semicolon)?;
        Ok(PhiCStmt::Return(Some(expr)))
    }
    pub fn parse_if_statement(&mut self) -> Result<PhiCStmt<'a>, PhiCParseError> {
        self.consume(PhiCTokenType::If)?;
        let statement = if self.position < self.tokens.len() {
            let next_token = &self.tokens[self.position];
            match next_token.token_type {
                PhiCTokenType::Var | PhiCTokenType::Val => Some(self.parse_symbol_statement()?),
                PhiCTokenType::Identifier => {
                    if self.position + 1 < self.tokens.len()
                        && self.tokens[self.position + 1].token_type == PhiCTokenType::Assign
                    {
                        Some(self.parse_symbol_statement()?)
                    } else {
                        None
                    }
                }
                _ => None,
            }
        } else {
            None
        };
        let condition = self.parse_expression()?;
        let then_block = self.parse_block()?;
        let else_block = if self.position < self.tokens.len()
            && self.tokens[self.position].token_type == PhiCTokenType::Else
        {
            self.position += 1;
            Some(self.parse_block()?)
        } else {
            None
        };

        if let Some(_) = statement {
            Ok(PhiCStmt::If(
                None,
                condition,
                PhiCBlock::new(then_block.statements),
                else_block
            ))
        } else {
            Ok(PhiCStmt::If(
                None,
                condition,
                PhiCBlock::new(then_block.statements),
                else_block
            ))
        }
    }
    pub fn parse_for_statement(&mut self) -> Result<PhiCStmt<'a>, PhiCParseError> {
        self.consume(PhiCTokenType::For)?;
        let statement = if self.position < self.tokens.len() {
            let next_token = &self.tokens[self.position];
            match next_token.token_type {
                PhiCTokenType::Var | PhiCTokenType::Val => Some(self.parse_symbol_statement()?),
                PhiCTokenType::Identifier => {
                    if self.position + 1 < self.tokens.len()
                        && self.tokens[self.position + 1].token_type == PhiCTokenType::Assign
                    {
                        Some(self.parse_symbol_statement()?)
                    } else {
                        None
                    }
                }
                _ => None,
            }
        } else {
            None
        };
        let condition = self.parse_expression()?;
        self.consume(PhiCTokenType::Semicolon)?;
        let increment = if self.position < self.tokens.len() {
            let next_token = &self.tokens[self.position];
            match next_token.token_type {
                PhiCTokenType::Identifier => {
                    if self.position + 1 < self.tokens.len()
                        && self.tokens[self.position + 1].token_type == PhiCTokenType::Assign
                    {
                        Some(self.parse_symbol_statement()?)
                    } else {
                        None
                    }
                }
                _ => None,
            }
        } else {
            None
        };
        let block = self.parse_block()?;
        if let Some(_) = statement {
            Ok(PhiCStmt::For(
                None,
                condition,
                block,
            ))
        } else {
            Ok(PhiCStmt::For(
                None,
                condition,
                block,
            ))
        }
    }
    pub fn parse_expression(&mut self) -> Result<PhiCExpr<'a>, PhiCParseError> {
        self.parse_add_expression()
    }

    pub fn parse_add_expression(&mut self) -> Result<PhiCExpr<'a>, PhiCParseError> {
        let mut left = self.parse_mul_expression()?;

        while self.position < self.tokens.len() {
            let current_token = &self.tokens[self.position];
            match current_token.token_type {
                PhiCTokenType::Add => {
                    self.consume(PhiCTokenType::Add)?;
                    let right = self.parse_mul_expression()?;
                    left = PhiCExpr::Binary(PhiCBinaryExpr::Add(Box::new(left), Box::new(right)));
                }
                PhiCTokenType::Sub => {
                    self.consume(PhiCTokenType::Sub)?;
                    let right = self.parse_mul_expression()?;
                    left = PhiCExpr::Binary(PhiCBinaryExpr::Sub(Box::new(left), Box::new(right)));
                }
                _ => break,
            }
        }

        Ok(left)
    }

    pub fn parse_mul_expression(&mut self) -> Result<PhiCExpr<'a>, PhiCParseError> {
        let mut left = self.parse_comparison_expr()?;

        while self.position < self.tokens.len() {
            let current_token = &self.tokens[self.position];
            match current_token.token_type {
                PhiCTokenType::Mul => {
                    self.consume(PhiCTokenType::Mul)?;
                    let right = self.parse_comparison_expr()?;
                    left = PhiCExpr::Binary(PhiCBinaryExpr::Mul(Box::new(left), Box::new(right)));
                }
                PhiCTokenType::Div => {
                    self.consume(PhiCTokenType::Div)?;
                    let right = self.parse_comparison_expr()?;
                    left = PhiCExpr::Binary(PhiCBinaryExpr::Div(Box::new(left), Box::new(right)));
                }
                PhiCTokenType::Rem => {
                    self.consume(PhiCTokenType::Rem)?;
                    let right = self.parse_comparison_expr()?;
                    left = PhiCExpr::Binary(PhiCBinaryExpr::Mod(Box::new(left), Box::new(right)));
                }
                _ => break,
            }
        }
        Ok(left)
    }
    pub fn parse_comparison_expr(&mut self) -> Result<PhiCExpr<'a>, PhiCParseError> {
        let mut left = self.parse_bitwise_expression()?;

        while self.position < self.tokens.len() {
            let current_token = &self.tokens[self.position];
            match current_token.token_type {
                PhiCTokenType::Gt => {
                    self.consume(PhiCTokenType::Gt)?;
                    let right = self.parse_bitwise_expression()?;
                    left = PhiCExpr::Binary(PhiCBinaryExpr::Gt(Box::new(left), Box::new(right)));
                }
                PhiCTokenType::Gte => {
                    self.consume(PhiCTokenType::Gte)?;
                    let right = self.parse_bitwise_expression()?;
                    left = PhiCExpr::Binary(PhiCBinaryExpr::Gte(Box::new(left), Box::new(right)));
                }
                PhiCTokenType::Lt => {
                    self.consume(PhiCTokenType::Lt)?;
                    let right = self.parse_bitwise_expression()?;
                    left = PhiCExpr::Binary(PhiCBinaryExpr::Lt(Box::new(left), Box::new(right)));
                }
                PhiCTokenType::Lte => {
                    self.consume(PhiCTokenType::Lte)?;
                    let right = self.parse_bitwise_expression()?;
                    left = PhiCExpr::Binary(PhiCBinaryExpr::Lte(Box::new(left), Box::new(right)));
                }
                PhiCTokenType::Eq => {
                    self.consume(PhiCTokenType::Eq)?;
                    let right = self.parse_bitwise_expression()?;
                    left = PhiCExpr::Binary(PhiCBinaryExpr::Eq(Box::new(left), Box::new(right)));
                }
                PhiCTokenType::Neq => {
                    self.consume(PhiCTokenType::Neq)?;
                    let right = self.parse_bitwise_expression()?;
                    left = PhiCExpr::Binary(PhiCBinaryExpr::Neq(Box::new(left), Box::new(right)));
                }
                _ => break,
            }
        }

        Ok(left)
    }
    pub fn parse_bitwise_expression(&mut self) -> Result<PhiCExpr<'a>, PhiCParseError> {
        let mut left = self.parse_primary_expression()?;

        while self.position < self.tokens.len() {
            let current_token = &self.tokens[self.position];
            match current_token.token_type {
                PhiCTokenType::And => {
                    self.consume(PhiCTokenType::And)?;
                    let right = self.parse_primary_expression()?;
                    left = PhiCExpr::Binary(PhiCBinaryExpr::And(Box::new(left), Box::new(right)));
                }
                PhiCTokenType::Or => {
                    self.consume(PhiCTokenType::Or)?;
                    let right = self.parse_primary_expression()?;
                    left = PhiCExpr::Binary(PhiCBinaryExpr::Or(Box::new(left), Box::new(right)));
                }
                PhiCTokenType::Xor => {
                    self.consume(PhiCTokenType::Xor)?;
                    let right = self.parse_primary_expression()?;
                    left = PhiCExpr::Binary(PhiCBinaryExpr::Xor(Box::new(left), Box::new(right)));
                }
                PhiCTokenType::Shl => {
                    self.consume(PhiCTokenType::Shl)?;
                    let right = self.parse_primary_expression()?;
                    left = PhiCExpr::Binary(PhiCBinaryExpr::Shl(Box::new(left), Box::new(right)));
                }
                PhiCTokenType::Shr => {
                    self.consume(PhiCTokenType::Shr)?;
                    let right = self.parse_primary_expression()?;
                    left = PhiCExpr::Binary(PhiCBinaryExpr::Shr(Box::new(left), Box::new(right)));
                }
                _ => break,
            }
        }
        Ok(left)
    }
    pub fn parse_primary_expression(&mut self) -> Result<PhiCExpr<'a>, PhiCParseError> {
        let current_token = self.tokens[self.position].clone();
        if let Ok(literal) = self.parse_literal() {
            Ok(literal)
        } else if let Ok(new) = self.parse_array() {
            Ok(new)
        } else if let Ok(new) = self.parse_array() {
            Ok(new)
        } else if current_token.token_type == PhiCTokenType::Identifier
            && self.position + 1 < self.tokens.len()
            && self.tokens[self.position + 1].token_type == PhiCTokenType::OpenParen
        {
            self.parse_call()
        } else if let Ok(qualifier) = self.parse_qualifier() {
            Ok(qualifier)
        } else {
            Err(PhiCParseError::UnexpectedToken(format!(
                "Expected literal, identifier, or call, found {:?}",
                current_token.token_type
            )))
        }
    }
    pub fn parse_literal(&mut self) -> Result<PhiCExpr<'a>, PhiCParseError> {
        let current_token = &self.tokens[self.position];
        match current_token.token_type {
            PhiCTokenType::BoolLiteral => self.parse_bool(),
            PhiCTokenType::CharLiteral => self.parse_char(),
            PhiCTokenType::FloatLiteral => self.parse_float(),
            PhiCTokenType::IntLiteral => self.parse_int(),
            _ => Err(PhiCParseError::UnexpectedToken(format!(
                "Expected literal, found {:?}",
                current_token.token_type
            ))),
        }
    }
    pub fn parse_qualifier(&mut self) -> Result<PhiCExpr<'a>, PhiCParseError> {
        let current_token = &self.tokens[self.position];
        match current_token.token_type {
            PhiCTokenType::Ref => {
                self.consume(PhiCTokenType::Ref)?;
                let identifier = self.consume(PhiCTokenType::Identifier)?;
                Ok(PhiCExpr::Qualifier(PhiCQualifierExpr::Reference(identifier.value.unwrap())))
            }
            PhiCTokenType::Mul => {
                self.consume(PhiCTokenType::Mul)?;
                let identifier = self.consume(PhiCTokenType::Identifier)?;
                Ok(PhiCExpr::Qualifier(PhiCQualifierExpr::Dereference(identifier.value.unwrap())))
            }
            PhiCTokenType::Identifier => {
                let identifier = self.consume(PhiCTokenType::Identifier)?;
                let current_token = &self.tokens[self.position];
                if current_token.token_type == PhiCTokenType::OpenSquare {
                    self.consume(PhiCTokenType::OpenSquare)?;
                    let index = self.parse_expression()?;
                    self.consume(PhiCTokenType::CloseSquare)?;
                    Ok(PhiCExpr::Qualifier(
                        PhiCQualifierExpr::Array(
                            Box::new(PhiCExpr::Qualifier(PhiCQualifierExpr::Variable(identifier.value.unwrap()))),
                            Box::new(index),
                        )
                    ))
                } else {
                    Ok(PhiCExpr::Qualifier(PhiCQualifierExpr::Variable(identifier.value.unwrap())))
                }
            }
            _ => Err(PhiCParseError::UnexpectedToken(format!(
                "Expected literal, found {:?}",
                current_token.token_type
            ))),
        }
    }
    pub fn parse_call(&mut self) -> Result<PhiCExpr<'a>, PhiCParseError> {
        let identifier = self.consume(PhiCTokenType::Identifier)?;
        self.consume(PhiCTokenType::OpenParen)?;
        let mut expr = vec![];
        if self.position < self.tokens.len()
            && self.tokens[self.position].token_type != PhiCTokenType::CloseParen
        {
            expr.push(self.parse_expression()?);
            while self.position < self.tokens.len()
                && self.tokens[self.position].token_type == PhiCTokenType::Comma
            {
                self.consume(PhiCTokenType::Comma)?;
                expr.push(self.parse_expression()?);
            }
        }

        self.consume(PhiCTokenType::CloseParen)?;
        Ok(PhiCExpr::Callable(PhiCCallableExpr::Call(identifier.value.unwrap(), expr)))
    }
    pub fn parse_array(&mut self) -> Result<PhiCExpr<'a>, PhiCParseError> {
        self.consume(PhiCTokenType::OpenSquare)?;
        let mut exprs = vec![];
        if self.position < self.tokens.len()
            && self.tokens[self.position].token_type != PhiCTokenType::CloseSquare
        {
            exprs.push(self.parse_expression()?);
            while self.position < self.tokens.len()
                && self.tokens[self.position].token_type == PhiCTokenType::Comma
            {
                self.consume(PhiCTokenType::Comma)?;
                exprs.push(self.parse_expression()?);
            }
        }
        self.consume(PhiCTokenType::CloseSquare)?;
        Ok(PhiCExpr::Array(PhiCArrayExpr::Elements(exprs)))
    }


    pub fn parse_bool(&mut self) -> Result<PhiCExpr<'a>, PhiCParseError> {
        let bool = self.consume(PhiCTokenType::BoolLiteral)?;
        Ok(PhiCExpr::Literal(PhiCLiteralExpr::Bool(bool.value.unwrap() == "true")))
    }
    pub fn parse_char(&mut self) -> Result<PhiCExpr<'a>, PhiCParseError> {
        let char = self.consume(PhiCTokenType::CharLiteral)?;
        Ok(PhiCExpr::Literal(PhiCLiteralExpr::Char(char.value.unwrap().chars().nth(1).unwrap())))
    }
    pub fn parse_float(&mut self) -> Result<PhiCExpr<'a>, PhiCParseError> {
        let float = self.consume(PhiCTokenType::FloatLiteral)?;
        Ok(PhiCExpr::Literal(PhiCLiteralExpr::Float64(float.value.unwrap().parse().unwrap())))
    }
    pub fn parse_int(&mut self) -> Result<PhiCExpr<'a>, PhiCParseError> {
        let int = self.consume(PhiCTokenType::IntLiteral)?;
        Ok(PhiCExpr::Literal(PhiCLiteralExpr::Int64(int.value.unwrap().parse().unwrap())))
    }
    pub fn parse_comptime_int(&mut self) -> Result<u32, PhiCParseError> {
        let int = self.consume(PhiCTokenType::IntLiteral)?;
        Ok(int.value.unwrap().parse().unwrap())
    }
}
