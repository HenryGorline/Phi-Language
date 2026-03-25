use phic_ir::indexmap::IndexMap;
use phic_ir::vm::func::phic_parameter::PhiCIRParameter;
use phic_ir::vm::object::phic_interface::PhiCIRInterfaceFunc;
use phic_ir::vm::types::phic_type::PhiCIRType;

use crate::ast::phic_block::PhiCBlock;
use crate::ast::phic_expr::PhiCExpr;
use crate::ast::phic_member::{PhiCClassMember, PhiCMember, PhiCVMNode};
use crate::ast::phic_stmt::{PhiCStmt, PhiCSwitchBranch, PhiCSwitchCase};
use crate::grammar::phic_lexer::PhiCLexer;
use crate::grammar::phic_parse_error::PhiCParseError;
use crate::grammar::phic_token::{PhiCToken, PhiCTokenType};

#[derive(Clone, Debug, PartialEq)]
pub struct PhiCParser {
    pub tokens: Vec<PhiCToken>,
    pub position: usize,
}
impl PhiCParser {
    pub fn new(name: String) -> PhiCParser {
        let mut lexer = PhiCLexer::new(name);
        PhiCParser {
            tokens: lexer.tokenize(),
            position: 0,
        }
    }
    pub fn consume(&mut self, expected_type: PhiCTokenType) -> Result<PhiCToken, PhiCParseError> {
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
    pub fn parse_module(&mut self) -> Result<PhiCVMNode, PhiCParseError> {
        self.consume(PhiCTokenType::Module)?;
        let identifier = self.consume(PhiCTokenType::Identifier)?;
        self.consume(PhiCTokenType::Semicolon)?;
        let mut members = vec![];
        while self.position < self.tokens.len() {
            if self.position < self.tokens.len() {
                let next_token = &self.tokens[self.position];
                match next_token.token_type {
                    PhiCTokenType::Fun | PhiCTokenType::Class | PhiCTokenType::Interface => {
                        let member = self.parse_member()?;
                        members.push(member);
                    }
                    _ => break,
                }
            }
        }
        Ok(PhiCVMNode::new(identifier.value.unwrap(), members))
    }
    pub fn parse_member(&mut self) -> Result<PhiCMember, PhiCParseError> {
        if let Ok(func) = self.parse_function() {
            Ok(PhiCMember::Function(func.0, func.1, func.2, func.3))
        } else if let Ok(class) = self.parse_class() {
            Ok(PhiCMember::Class(class.0, class.1, class.2))
        } else if let Ok(interface) = self.parse_interface() {
            Ok(PhiCMember::Interface(interface.0, interface.1))
        } else {
            Err(PhiCParseError::UnexpectedToken(
                "Expected function definition".to_string(),
            ))
        }
    }
    pub fn parse_function(
        &mut self,
    ) -> Result<
        (
            String,
            IndexMap<String, PhiCIRParameter>,
            PhiCIRType,
            PhiCBlock,
        ),
        PhiCParseError,
    > {
        self.consume(PhiCTokenType::Fun)?;
        let identifier = self.consume(PhiCTokenType::Identifier)?;
        let arguments = self.parse_parameters()?;
        let return_type = self.parse_type()?;
        let statements = self.parse_block()?;
        Ok((
            identifier.value.unwrap(),
            arguments,
            return_type,
            statements,
        ))
    }
    pub fn parse_parameters(
        &mut self,
    ) -> Result<IndexMap<String, PhiCIRParameter>, PhiCParseError> {
        self.consume(PhiCTokenType::OpenParen)?;
        let mut arguments: IndexMap<String, PhiCIRParameter> = IndexMap::new();
        while self.position < self.tokens.len()
            && self.tokens[self.position].token_type != PhiCTokenType::CloseParen
        {
            let type_decl = self.parse_type()?;
            let identifier = self.consume(PhiCTokenType::Identifier)?;
            arguments.insert(
                identifier.value.unwrap(),
                PhiCIRParameter::new(type_decl, true),
            );
            if self.position < self.tokens.len()
                && self.tokens[self.position].token_type == PhiCTokenType::Comma
            {
                self.consume(PhiCTokenType::Comma)?;
            }
        }
        self.consume(PhiCTokenType::CloseParen)?;
        Ok(arguments)
    }
    pub fn parse_class(
        &mut self,
    ) -> Result<
        (
            String,
            IndexMap<String, PhiCIRParameter>,
            Vec<PhiCClassMember>,
        ),
        PhiCParseError,
    > {
        self.consume(PhiCTokenType::Class)?;
        let identifier = self.consume(PhiCTokenType::Identifier)?;
        let properties = self.parse_parameters()?;
        let implementation = self.parse_implementation()?;
        Ok((identifier.value.unwrap(), properties, implementation))
    }
    pub fn parse_interface(
        &mut self,
    ) -> Result<(String, IndexMap<String, PhiCIRInterfaceFunc>), PhiCParseError> {
        self.consume(PhiCTokenType::Interface)?;
        let identifier = self.consume(PhiCTokenType::Identifier)?;
        self.consume(PhiCTokenType::OpenBrace)?;
        let mut functions = IndexMap::new();
        while self.position < self.tokens.len()
            && self.tokens[self.position].token_type != PhiCTokenType::CloseBrace
        {
            let func = self.parse_interface_function()?;
            functions.insert(func.name.clone(), func);
        }
        self.consume(PhiCTokenType::CloseBrace)?;
        Ok((identifier.value.unwrap(), functions))
    }
    pub fn parse_interface_function(&mut self) -> Result<PhiCIRInterfaceFunc, PhiCParseError> {
        self.consume(PhiCTokenType::Fun)?;
        let identifier = self.consume(PhiCTokenType::Identifier)?;
        let arguments = self.parse_parameters()?;
        let return_type = self.parse_type()?;
        self.consume(PhiCTokenType::Semicolon)?;
        Ok(PhiCIRInterfaceFunc::new(
            identifier.value.unwrap(),
            arguments,
            vec![return_type],
        ))
    }
    pub fn parse_implementation(&mut self) -> Result<Vec<PhiCClassMember>, PhiCParseError> {
        self.consume(PhiCTokenType::OpenBrace)?;
        let mut functions = Vec::new();
        while self.position < self.tokens.len()
            && self.tokens[self.position].token_type != PhiCTokenType::CloseBrace
        {
            let token = self.tokens[self.position].clone();
            if token.token_type == PhiCTokenType::Fun {
                let function = self.parse_function()?;
                functions.push(PhiCClassMember::Function(
                    function.0, function.1, function.2, function.3,
                ));
            } else {
                return Err(PhiCParseError::UnexpectedToken(format!(
                    "Expected 'fun' or 'var' after access modifier, found {:?}",
                    token.token_type
                )));
            }
        }
        self.consume(PhiCTokenType::CloseBrace)?;
        Ok(functions)
    }
    pub fn parse_type(&mut self) -> Result<PhiCIRType, PhiCParseError> {
        let token = &self.tokens[self.position];
        match token.token_type {
            PhiCTokenType::Void => {
                self.consume(PhiCTokenType::Void)?;
                Ok(PhiCIRType::Void)
            }
            PhiCTokenType::Unknown => {
                self.consume(PhiCTokenType::Unknown)?;
                Ok(PhiCIRType::Unknown)
            }
            PhiCTokenType::Bool => {
                self.consume(PhiCTokenType::Bool)?;
                Ok(PhiCIRType::Bool)
            }
            PhiCTokenType::Char => {
                self.consume(PhiCTokenType::Char)?;
                Ok(PhiCIRType::Char)
            }
            PhiCTokenType::Float32 => {
                self.consume(PhiCTokenType::Float32)?;
                Ok(PhiCIRType::Float32)
            }
            PhiCTokenType::Float64 => {
                self.consume(PhiCTokenType::Float64)?;
                Ok(PhiCIRType::Float64)
            }
            PhiCTokenType::Int8 => {
                self.consume(PhiCTokenType::Int8)?;
                Ok(PhiCIRType::Int8)
            }
            PhiCTokenType::Int16 => {
                self.consume(PhiCTokenType::Int16)?;
                Ok(PhiCIRType::Int16)
            }
            PhiCTokenType::Int32 => {
                self.consume(PhiCTokenType::Int32)?;
                Ok(PhiCIRType::Int32)
            }
            PhiCTokenType::Int64 => {
                self.consume(PhiCTokenType::Int64)?;
                Ok(PhiCIRType::Int64)
            }
            PhiCTokenType::Bit8 => {
                self.consume(PhiCTokenType::Bit8)?;
                Ok(PhiCIRType::Bit8)
            }
            PhiCTokenType::Bit16 => {
                self.consume(PhiCTokenType::Bit16)?;
                Ok(PhiCIRType::Bit16)
            }
            PhiCTokenType::Bit32 => {
                self.consume(PhiCTokenType::Bit32)?;
                Ok(PhiCIRType::Bit32)
            }
            PhiCTokenType::Bit64 => {
                self.consume(PhiCTokenType::Bit64)?;
                Ok(PhiCIRType::Bit64)
            }
            PhiCTokenType::Ref => {
                self.consume(PhiCTokenType::Ref)?;
                let inner_type = self.parse_type()?;
                Ok(PhiCIRType::Ref(Box::new(inner_type), String::from("")))
            }
            PhiCTokenType::And => {
                self.consume(PhiCTokenType::And)?;
                let inner_type = self.parse_type()?;
                Ok(PhiCIRType::Ref(Box::new(inner_type), String::from("")))
            }
            PhiCTokenType::OpenSquare => {
                self.consume(PhiCTokenType::OpenSquare)?;
                let token = &self.tokens[self.position];
                if token.token_type == PhiCTokenType::And {
                    self.consume(PhiCTokenType::And)?;
                    self.consume(PhiCTokenType::CloseSquare)?;
                    let inner_type = self.parse_type()?;
                    Ok(PhiCIRType::Span(Box::new(inner_type)))
                } else {
                    self.consume(PhiCTokenType::CloseSquare)?;
                    let inner_type = self.parse_type()?;
                    Ok(PhiCIRType::Slice(Box::new(inner_type)))
                }
            }
            PhiCTokenType::Class => {
                self.consume(PhiCTokenType::Class)?;
                let identifier = self.consume(PhiCTokenType::Identifier)?;
                Ok(PhiCIRType::Class(identifier.value.unwrap()))
            }
            PhiCTokenType::Interface => {
                self.consume(PhiCTokenType::Interface)?;
                let identifier = self.consume(PhiCTokenType::Identifier)?;
                Ok(PhiCIRType::Interface(identifier.value.unwrap()))
            }
            _ => Err(PhiCParseError::UnexpectedToken(format!(
                "Expected type, found {:?}",
                token.token_type
            ))),
        }
    }
    pub fn parse_block(&mut self) -> Result<PhiCBlock, PhiCParseError> {
        self.consume(PhiCTokenType::OpenBrace)?;
        let mut statements = Vec::new();
        while self.position < self.tokens.len()
            && self.tokens[self.position].token_type != PhiCTokenType::CloseBrace
        {
            statements.push(self.parse_statement()?);
        }
        self.consume(PhiCTokenType::CloseBrace)?;
        Ok(PhiCBlock { statements })
    }
    pub fn parse_statement(&mut self) -> Result<PhiCStmt, PhiCParseError> {
        if let Ok(token) = self.parse_symbol_statement() {
            Ok(token)
        } else if let Ok(token) = self.parse_return_statement() {
            Ok(token)
        } else if let Ok(token) = self.parse_if_statement() {
            Ok(token)
        } else if let Ok(token) = self.parse_assert_statement() {
            Ok(token)
        } else if let Ok(token) = self.parse_switch_statement() {
            Ok(token)
        } else if let Ok(token) = self.parse_for_statement() {
            Ok(token)
        } else {
            Err(PhiCParseError::UnexpectedToken(format!(
                "Expected statement, found end of input"
            )))
        }
    }
    pub fn parse_symbol_statement(&mut self) -> Result<PhiCStmt, PhiCParseError> {
        let original_position = self.position;

        if let Ok(token) = self.parse_var_statement() {
            Ok(token)
        } else {
            self.position = original_position;
            if let Ok(token) = self.parse_val_statement() {
                Ok(token)
            } else {
                self.position = original_position;
                if let Ok(token) = self.parse_deref_assign_statement() {
                    Ok(token)
                } else {
                    self.position = original_position;
                    if let Ok(token) = self.parse_object_assign_statement() {
                        Ok(token)
                    } else {
                        self.position = original_position;
                        if let Ok(token) = self.parse_span_assign_statement() {
                            Ok(token)
                        } else {
                            self.position = original_position;
                            if let Ok(token) = self.parse_assign_statement() {
                                Ok(token)
                            } else {
                                self.position = original_position;
                                Err(PhiCParseError::UnexpectedToken(format!(
                                    "Expected statement, found end of input"
                                )))
                            }
                        }
                    }
                }
            }
        }
    }
    pub fn parse_var_statement(&mut self) -> Result<PhiCStmt, PhiCParseError> {
        self.consume(PhiCTokenType::Var)?;
        let identifier = self.consume(PhiCTokenType::Identifier)?;
        if let Ok(_) = self.consume(PhiCTokenType::Colon) {
            let type_decl = self.parse_type()?;
            let assignment = self.parse_assignment()?;
            self.consume(PhiCTokenType::Semicolon)?;
            Ok(PhiCStmt::VarDecl(
                identifier.value.unwrap(),
                Some(type_decl),
                assignment,
            ))
        } else {
            let assignment = self.parse_assignment()?;
            self.consume(PhiCTokenType::Semicolon)?;
            Ok(PhiCStmt::VarDecl(
                identifier.value.unwrap(),
                None,
                assignment,
            ))
        }
    }
    pub fn parse_val_statement(&mut self) -> Result<PhiCStmt, PhiCParseError> {
        self.consume(PhiCTokenType::Val)?;
        let identifier = self.consume(PhiCTokenType::Identifier)?;
        let assignment = self.parse_assignment()?;
        self.consume(PhiCTokenType::Semicolon)?;
        Ok(PhiCStmt::ValDecl(identifier.value.unwrap(), assignment))
    }
    pub fn parse_span_assign_statement(&mut self) -> Result<PhiCStmt, PhiCParseError> {
        let identifier = self.consume(PhiCTokenType::Identifier)?;
        self.consume(PhiCTokenType::OpenSquare)?;
        let expr = self.parse_expression()?;
        self.consume(PhiCTokenType::CloseSquare)?;
        let assignment = self.parse_assignment()?;
        self.consume(PhiCTokenType::Semicolon)?;
        Ok(PhiCStmt::SpanAssign(
            identifier.value.unwrap(),
            expr,
            assignment,
        ))
    }
    pub fn parse_object_assign_statement(&mut self) -> Result<PhiCStmt, PhiCParseError> {
        let identifier = self.consume(PhiCTokenType::Identifier)?;
        self.consume(PhiCTokenType::Dot)?;
        let field = self.consume(PhiCTokenType::Identifier)?;
        let assignment = self.parse_assignment()?;
        self.consume(PhiCTokenType::Semicolon)?;
        Ok(PhiCStmt::ObjectAssign(
            identifier.value.unwrap(),
            field.value.unwrap(),
            assignment,
        ))
    }
    pub fn parse_deref_assign_statement(&mut self) -> Result<PhiCStmt, PhiCParseError> {
        self.consume(PhiCTokenType::Mul)?;
        let identifier = self.consume(PhiCTokenType::Identifier)?;
        let assignment = self.parse_assignment()?;
        self.consume(PhiCTokenType::Semicolon)?;
        Ok(PhiCStmt::DeRefAssign(identifier.value.unwrap(), assignment))
    }
    pub fn parse_assign_statement(&mut self) -> Result<PhiCStmt, PhiCParseError> {
        let identifier = self.consume(PhiCTokenType::Identifier)?;
        let assignment = self.parse_assignment()?;
        self.consume(PhiCTokenType::Semicolon)?;
        Ok(PhiCStmt::Assign(identifier.value.unwrap(), assignment))
    }
    pub fn parse_assignment(&mut self) -> Result<PhiCExpr, PhiCParseError> {
        self.consume(PhiCTokenType::Assign)?;
        self.parse_expression()
    }
    pub fn parse_return_statement(&mut self) -> Result<PhiCStmt, PhiCParseError> {
        self.consume(PhiCTokenType::Return)?;
        let expr = self.parse_expression();
        self.consume(PhiCTokenType::Semicolon)?;
        if let Ok(expr) = expr {
            Ok(PhiCStmt::Return(Some(expr)))
        } else {
            Ok(PhiCStmt::Return(None))
        }
    }
    pub fn parse_if_statement(&mut self) -> Result<PhiCStmt, PhiCParseError> {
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

        if let Some(statement) = statement {
            Ok(PhiCStmt::If(
                Some(Box::new(statement)),
                condition,
                then_block.statements,
                else_block.map(|b| b.statements),
            ))
        } else {
            Ok(PhiCStmt::If(
                None,
                condition,
                then_block.statements,
                else_block.map(|b| b.statements),
            ))
        }
    }
    pub fn parse_switch_statement(&mut self) -> Result<PhiCStmt, PhiCParseError> {
        self.consume(PhiCTokenType::Switch)?;
        let condition = self.parse_expression()?;
        let mut branches = vec![];
        self.consume(PhiCTokenType::OpenBrace)?;
        while self.position < self.tokens.len()
            && self.tokens[self.position].token_type != PhiCTokenType::CloseBrace
        {
            branches.push(self.parse_switch_branch()?);
        }
        self.consume(PhiCTokenType::CloseBrace)?;
        Ok(PhiCStmt::Switch(None,condition, branches))
    }
    pub fn parse_switch_branch(&mut self) -> Result<PhiCSwitchBranch, PhiCParseError> {
        self.consume(PhiCTokenType::Case)?;
        let cases = self.parse_switch_cases()?;
        let block = self.parse_block()?;
        Ok(PhiCSwitchBranch::new(cases, block))
    }
    pub fn parse_switch_cases(&mut self) -> Result<Vec<PhiCSwitchCase>, PhiCParseError> {
        self.consume(PhiCTokenType::OpenParen)?;
        let mut cases = vec![];
        if self.position < self.tokens.len()
            && self.tokens[self.position].token_type != PhiCTokenType::CloseParen
        {
            cases.push(self.parse_switch_case()?);
            while self.position < self.tokens.len()
                && self.tokens[self.position].token_type == PhiCTokenType::Comma
            {
                self.consume(PhiCTokenType::Comma)?;
                cases.push(self.parse_switch_case()?);
            }
        }
        self.consume(PhiCTokenType::CloseParen)?;
        Ok(cases)
    }
    pub fn parse_switch_case(&mut self) -> Result<PhiCSwitchCase, PhiCParseError> {
        let token = self.tokens[self.position].clone();
        match token.token_type {
            PhiCTokenType::Is => {
                self.consume(PhiCTokenType::Is)?;
                let expr = self.parse_expression();
                if let Ok(expr) = expr {
                    Ok(PhiCSwitchCase::Expr(expr))
                }
                else {
                    Ok(PhiCSwitchCase::Expr(PhiCExpr::Bool(true)))
                }
            }
            _ => {
                Ok(PhiCSwitchCase::Expr(PhiCExpr::Bool(true)))
            }
        }
        
    }
    
    pub fn parse_assert_statement(&mut self) -> Result<PhiCStmt, PhiCParseError> {
        self.consume(PhiCTokenType::Assert)?;
        let condition = self.parse_expression()?;
        self.consume(PhiCTokenType::Else)?;
        let block = self.parse_block()?;
        Ok(PhiCStmt::Assert(condition, block.statements))
    }
    pub fn parse_for_statement(&mut self) -> Result<PhiCStmt, PhiCParseError> {
        self.consume(PhiCTokenType::For)?;
        let mut statement = None;
        let mut condition = None;
        let mut increment = None;
        if self.position < self.tokens.len() {
            let next_token = &self.tokens[self.position];
            match next_token.token_type {
                PhiCTokenType::Var | PhiCTokenType::Val => {
                    statement = Some(self.parse_symbol_statement()?);
                }
                PhiCTokenType::Identifier => {
                    if self.position + 1 < self.tokens.len()
                        && self.tokens[self.position + 1].token_type == PhiCTokenType::Assign
                    {
                        let identifier = self.consume(PhiCTokenType::Identifier)?;
                        self.consume(PhiCTokenType::Assign)?;
                        let expr = self.parse_expression()?;
                        statement = Some(PhiCStmt::Assign(identifier.value.unwrap(), expr));
                    }
                }
                _ => {}
            }
        }
        condition = Some(self.parse_expression()?);
        if self.position < self.tokens.len()
            && self.tokens[self.position].token_type == PhiCTokenType::Semicolon
        {
            self.consume(PhiCTokenType::Semicolon)?;
            if self.position < self.tokens.len() {
                let next_token = &self.tokens[self.position];
                match next_token.token_type {
                    PhiCTokenType::Identifier => {
                        if self.position + 1 < self.tokens.len()
                            && self.tokens[self.position + 1].token_type == PhiCTokenType::Assign
                        {
                            increment = Some(self.parse_symbol_statement()?);
                        }
                    }
                    _ => {}
                }
            }
        }

        let block = self.parse_block()?;

        Ok(PhiCStmt::For(
            statement.map(|s| Box::new(s)),
            condition.unwrap(),
            increment.map(|a| Box::new(a)),
            block.statements,
        ))
    }
    pub fn parse_expression(&mut self) -> Result<PhiCExpr, PhiCParseError> {
        self.parse_add_expression()
    }

    pub fn parse_add_expression(&mut self) -> Result<PhiCExpr, PhiCParseError> {
        let mut left = self.parse_mul_expression()?;

        while self.position < self.tokens.len() {
            let current_token = &self.tokens[self.position];
            match current_token.token_type {
                PhiCTokenType::Add => {
                    self.consume(PhiCTokenType::Add)?;
                    let right = self.parse_mul_expression()?;
                    left = PhiCExpr::Add(Box::new(left), Box::new(right));
                }
                PhiCTokenType::Sub => {
                    self.consume(PhiCTokenType::Sub)?;
                    let right = self.parse_mul_expression()?;
                    left = PhiCExpr::Sub(Box::new(left), Box::new(right));
                }
                _ => break,
            }
        }

        Ok(left)
    }

    pub fn parse_mul_expression(&mut self) -> Result<PhiCExpr, PhiCParseError> {
        let mut left = self.parse_comparison_expr()?;

        while self.position < self.tokens.len() {
            let current_token = &self.tokens[self.position];
            match current_token.token_type {
                PhiCTokenType::Mul => {
                    self.consume(PhiCTokenType::Mul)?;
                    let right = self.parse_comparison_expr()?;
                    left = PhiCExpr::Mul(Box::new(left), Box::new(right));
                }
                PhiCTokenType::Div => {
                    self.consume(PhiCTokenType::Div)?;
                    let right = self.parse_comparison_expr()?;
                    left = PhiCExpr::Div(Box::new(left), Box::new(right));
                }
                PhiCTokenType::Rem => {
                    self.consume(PhiCTokenType::Rem)?;
                    let right = self.parse_comparison_expr()?;
                    left = PhiCExpr::Div(Box::new(left), Box::new(right));
                }
                _ => break,
            }
        }
        Ok(left)
    }
    pub fn parse_comparison_expr(&mut self) -> Result<PhiCExpr, PhiCParseError> {
        let mut left = self.parse_bitwise_expression()?;

        while self.position < self.tokens.len() {
            let current_token = &self.tokens[self.position];
            match current_token.token_type {
                PhiCTokenType::Gt => {
                    self.consume(PhiCTokenType::Gt)?;
                    let right = self.parse_bitwise_expression()?;
                    left = PhiCExpr::Gt(Box::new(left), Box::new(right));
                }
                PhiCTokenType::Gte => {
                    self.consume(PhiCTokenType::Gte)?;
                    let right = self.parse_bitwise_expression()?;
                    left = PhiCExpr::Gte(Box::new(left), Box::new(right));
                }
                PhiCTokenType::Lt => {
                    self.consume(PhiCTokenType::Lt)?;
                    let right = self.parse_bitwise_expression()?;
                    left = PhiCExpr::Lt(Box::new(left), Box::new(right));
                }
                PhiCTokenType::Lte => {
                    self.consume(PhiCTokenType::Lte)?;
                    let right = self.parse_bitwise_expression()?;
                    left = PhiCExpr::Lte(Box::new(left), Box::new(right));
                }
                PhiCTokenType::Eq => {
                    self.consume(PhiCTokenType::Eq)?;
                    let right = self.parse_bitwise_expression()?;
                    left = PhiCExpr::Eq(Box::new(left), Box::new(right));
                }
                PhiCTokenType::Neq => {
                    self.consume(PhiCTokenType::Neq)?;
                    let right = self.parse_bitwise_expression()?;
                    left = PhiCExpr::Neq(Box::new(left), Box::new(right));
                }
                _ => break,
            }
        }

        Ok(left)
    }
    pub fn parse_bitwise_expression(&mut self) -> Result<PhiCExpr, PhiCParseError> {
        let mut left = self.parse_primary_expression()?;

        while self.position < self.tokens.len() {
            let current_token = &self.tokens[self.position];
            match current_token.token_type {
                PhiCTokenType::And => {
                    self.consume(PhiCTokenType::And)?;
                    let right = self.parse_primary_expression()?;
                    left = PhiCExpr::And(Box::new(left), Box::new(right));
                }
                PhiCTokenType::Or => {
                    self.consume(PhiCTokenType::Or)?;
                    let right = self.parse_primary_expression()?;
                    left = PhiCExpr::Or(Box::new(left), Box::new(right));
                }
                PhiCTokenType::Xor => {
                    self.consume(PhiCTokenType::Xor)?;
                    let right = self.parse_primary_expression()?;
                    left = PhiCExpr::Xor(Box::new(left), Box::new(right));
                }
                PhiCTokenType::Shl => {
                    self.consume(PhiCTokenType::Shl)?;
                    let right = self.parse_primary_expression()?;
                    left = PhiCExpr::Shl(Box::new(left), Box::new(right));
                }
                PhiCTokenType::Shr => {
                    self.consume(PhiCTokenType::Shr)?;
                    let right = self.parse_primary_expression()?;
                    left = PhiCExpr::Shr(Box::new(left), Box::new(right));
                }
                _ => break,
            }
        }
        Ok(left)
    }
    pub fn parse_primary_expression(&mut self) -> Result<PhiCExpr, PhiCParseError> {
        let current_token = self.tokens[self.position].clone();
        if let Ok(literal) = self.parse_literal() {
            Ok(literal)
        } else if let Ok(new) = self.parse_as() {
            Ok(new)
        } else if let Ok(new) = self.parse_span() {
            Ok(new)
        } else if let Ok(new) = self.parse_slice() {
            Ok(new)
        } else if let Ok(new) = self.parse_new() {
            Ok(new)
        } else if current_token.token_type == PhiCTokenType::Identifier
            && self.position + 1 < self.tokens.len()
            && (self.tokens[self.position + 1].token_type == PhiCTokenType::OpenParen
                || (self.tokens[self.position + 1].token_type == PhiCTokenType::Dot
                    && self.position + 2 < self.tokens.len()
                    && self.tokens[self.position + 2].token_type == PhiCTokenType::Identifier
                    && self.position + 3 < self.tokens.len()
                    && self.tokens[self.position + 3].token_type == PhiCTokenType::OpenParen))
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
    pub fn parse_literal(&mut self) -> Result<PhiCExpr, PhiCParseError> {
        let current_token = &self.tokens[self.position];
        match current_token.token_type {
            PhiCTokenType::BoolLiteral => self.parse_bool(),
            PhiCTokenType::CharLiteral => self.parse_char(),
            PhiCTokenType::FloatLiteral => self.parse_float(),
            PhiCTokenType::IntLiteral => self.parse_int(),
            PhiCTokenType::BitLiteral => self.parse_bit(),
            _ => Err(PhiCParseError::UnexpectedToken(format!(
                "Expected literal, found {:?}",
                current_token.token_type
            ))),
        }
    }
    pub fn parse_qualifier(&mut self) -> Result<PhiCExpr, PhiCParseError> {
        let current_token = &self.tokens[self.position];
        match current_token.token_type {
            PhiCTokenType::Ref => {
                self.consume(PhiCTokenType::Ref)?;
                let identifier = self.consume(PhiCTokenType::Identifier)?;
                Ok(PhiCExpr::RefQualifier(identifier.value.unwrap()))
            }
            PhiCTokenType::Mul => {
                self.consume(PhiCTokenType::Mul)?;
                let identifier = self.consume(PhiCTokenType::Identifier)?;
                Ok(PhiCExpr::DeRefQualifier(identifier.value.unwrap()))
            }
            PhiCTokenType::Identifier => {
                let identifier = self.consume(PhiCTokenType::Identifier)?;
                let current_token = &self.tokens[self.position];
                if current_token.token_type == PhiCTokenType::OpenSquare {
                    self.consume(PhiCTokenType::OpenSquare)?;
                    let index = self.parse_expression()?;
                    self.consume(PhiCTokenType::CloseSquare)?;
                    Ok(PhiCExpr::SpanQualifier(
                        Box::new(index),
                        identifier.value.unwrap(),
                    ))
                } else if current_token.token_type == PhiCTokenType::Dot {
                    self.consume(PhiCTokenType::Dot)?;
                    let field = self.consume(PhiCTokenType::Identifier)?;
                    Ok(PhiCExpr::ObjectQualifier(
                        identifier.value.unwrap(),
                        field.value.unwrap(),
                    ))
                } else {
                    Ok(PhiCExpr::Qualifier(identifier.value.unwrap()))
                }
            }
            _ => Err(PhiCParseError::UnexpectedToken(format!(
                "Expected literal, found {:?}",
                current_token.token_type
            ))),
        }
    }
    pub fn parse_call(&mut self) -> Result<PhiCExpr, PhiCParseError> {
        let identifier = self.consume(PhiCTokenType::Identifier)?;
        let token = &self.tokens[self.position];
        if token.token_type == PhiCTokenType::Dot {
            self.consume(PhiCTokenType::Dot)?;
            let field = self.consume(PhiCTokenType::Identifier)?;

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
            Ok(PhiCExpr::CallVirtual(
                identifier.value.unwrap(),
                field.value.unwrap(),
                expr,
            ))
        } else {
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
            Ok(PhiCExpr::Call(identifier.value.unwrap(), expr))
        }
    }
    pub fn parse_span(&mut self) -> Result<PhiCExpr, PhiCParseError> {
        self.consume(PhiCTokenType::And)?;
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
        Ok(PhiCExpr::NewSpan(exprs))
    }
    pub fn parse_slice(&mut self) -> Result<PhiCExpr, PhiCParseError> {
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
        Ok(PhiCExpr::NewSlice(exprs))
    }
    pub fn parse_as(&mut self) -> Result<PhiCExpr, PhiCParseError> {
        self.consume(PhiCTokenType::OpenParen)?;
        let type_decl = self.parse_type()?;
        self.consume(PhiCTokenType::CloseParen)?;
        let expr = self.parse_expression()?;
        Ok(PhiCExpr::As(Box::new(expr), type_decl))
    }
    pub fn parse_new(&mut self) -> Result<PhiCExpr, PhiCParseError> {
        self.consume(PhiCTokenType::New)?;
        let token = &self.tokens[self.position];
        if token.token_type == PhiCTokenType::OpenParen {
            self.consume(PhiCTokenType::OpenParen)?;
            let expr = self.parse_expression()?;
            self.consume(PhiCTokenType::CloseParen)?;
            return Ok(PhiCExpr::NewStore(Box::new(expr)));
        } else {
            let type_decl = self.parse_type()?;
            Ok(PhiCExpr::New(type_decl))
        }
    }

    pub fn parse_bool(&mut self) -> Result<PhiCExpr, PhiCParseError> {
        let bool = self.consume(PhiCTokenType::BoolLiteral)?;
        Ok(PhiCExpr::Bool(bool.value.unwrap() == "true"))
    }
    pub fn parse_char(&mut self) -> Result<PhiCExpr, PhiCParseError> {
        let char_token = self.consume(PhiCTokenType::CharLiteral)?;
        let char_str = char_token.value.unwrap();
        if char_str.len() >= 3 && char_str.chars().nth(1) == Some('\\') {
            let escaped_char = match char_str.chars().nth(2) {
                Some('n') => '\n',
                Some('t') => '\t',
                Some('r') => '\r',
                Some('\\') => '\\',
                Some('\'') => '\'',
                Some('0') => '\0',
                Some(c) => c,
                None => {
                    return Err(PhiCParseError::UnexpectedToken(
                        "Invalid escape sequence".to_string(),
                    ));
                }
            };
            Ok(PhiCExpr::Char(escaped_char))
        } else {
            Ok(PhiCExpr::Char(char_str.chars().nth(1).unwrap()))
        }
    }
    pub fn parse_float(&mut self) -> Result<PhiCExpr, PhiCParseError> {
        let float = self.consume(PhiCTokenType::FloatLiteral)?;
        Ok(PhiCExpr::Float64(float.value.unwrap().parse().unwrap()))
    }
    pub fn parse_int(&mut self) -> Result<PhiCExpr, PhiCParseError> {
        let int = self.consume(PhiCTokenType::IntLiteral)?;
        Ok(PhiCExpr::Int64(int.value.unwrap().parse().unwrap()))
    }
    pub fn parse_bit(&mut self) -> Result<PhiCExpr, PhiCParseError> {
        let bit = self.consume(PhiCTokenType::BitLiteral)?;
        let bit_str = bit.value.unwrap();
        let binary_part = &bit_str[2..];
        let bit_count = binary_part.len();

        let value = u64::from_str_radix(binary_part, 2).unwrap();

        match bit_count {
            0..=8 => Ok(PhiCExpr::Bit8(value as i64)),
            9..=16 => Ok(PhiCExpr::Bit16(value as i64)),
            17..=32 => Ok(PhiCExpr::Bit32(value as i64)),
            33..=64 => Ok(PhiCExpr::Bit64(value as i64)),
            _ => Err(PhiCParseError::UnexpectedToken(
                "Binary literal too long (max 64 bits)".to_string(),
            )),
        }
    }
    pub fn parse_comptime_int(&mut self) -> Result<u32, PhiCParseError> {
        let int = self.consume(PhiCTokenType::IntLiteral)?;
        Ok(int.value.unwrap().parse().unwrap())
    }
}
