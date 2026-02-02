use crate::compiler::phi_module::PhiDecl;
use crate::expr::phi_expr::PhiExpr;
use crate::func::phi_func::{PhiFunc, PhiFuncType};
use crate::object::phi_class::{PhiClass, PhiClassParameter, WithClause};
use crate::object::phi_impl::PhiImpl;
use crate::object::phi_trait::{PhiTrait};
use crate::stmt::phi_block::PhiBlock;
use crate::stmt::phi_stmt::{PhiMatchCase, PhiStmt};
use crate::sym::phi_parameter::PhiParameter;
use crate::types::phi_type::PhiType;
use crate::types::phi_type_parameter::PhiTypeParameter;
use crate::types::pointer_data::{AddressType, PointerData};
use nom::IResult;
use nom::branch::alt;
use nom::bytes::complete::{escaped, is_not, tag, take_while_m_n};
use nom::character::complete::{alpha1, alphanumeric1, anychar, digit1, multispace0, multispace1};
use nom::combinator::{map, opt, recognize, value};
use nom::multi::{many0, separated_list0, separated_list1};
use nom::sequence::{delimited, tuple};
use crate::expr::phi_arg::PhiArg;

pub fn parse_identifier(input: &str) -> IResult<&str, String> {
    map(
        recognize(tuple((alpha1, many0(alphanumeric1)))),
        |s: &str| s.to_string(),
    )(input)
}
pub fn parse_module(code: &str) -> IResult<&str, (String, Vec<PhiDecl>)> {
    map(
        tuple((
            tag("module"),
            multispace1,
            parse_identifier,
            multispace0,
            tag("{"),
            multispace0,
            separated_list0(multispace1, parse_module_decl),
            multispace0,
            tag("}"),
        )),
        |(_, _, name, _, _, _, decls, _, _)| (name, decls),
    )(code)
}
pub fn parse_module_decl(code: &str) -> IResult<&str, PhiDecl> {
    alt((
        map(parse_function, |fun| PhiDecl::Func(fun)),
        map(parse_class, |record| PhiDecl::Class(record)),
        map(parse_trait, |tr| PhiDecl::Trait(tr)),
    ))(code)
}
pub fn parse_function(input: &str) -> IResult<&str, PhiFunc> {
    map(
        tuple((
            tag("func"),
            multispace1,
            parse_identifier,
            opt(parse_type_parameters),
            tag("("),
            parse_parameters,
            tag(")"),
            multispace0,
            opt(parse_type),
            multispace0,
            parse_block,
        )),
        |(_, _, name, type_parameters, _, params, _, _, return_type, _, block)| {
            PhiFunc::new(
                name,
                type_parameters.unwrap_or(vec![]),
                params,
                return_type.unwrap_or(PhiType::Void),
                block,
                PhiFuncType::Default,
            )
        },
    )(input)
}
pub fn parse_type_parameters(input: &str) -> IResult<&str, Vec<PhiTypeParameter>> {
    map(
        tuple((
            tag("<"),
            multispace0,
            separated_list0(
                tuple((multispace0, tag(","), multispace0)),
                parse_type_parameter,
            ),
            multispace0,
            tag(">"),
        )),
        |(_, _, types, _, _)| types,
    )(input)
}
pub fn parse_type_arguments(input: &str) -> IResult<&str, Vec<PhiType>> {
    map(
        tuple((
            tag("<"),
            multispace0,
            separated_list0(tuple((multispace0, tag(","), multispace0)), parse_type),
            multispace0,
            tag(">"),
        )),
        |(_, _, types, _, _)| types,
    )(input)
}
pub fn parse_type_parameter(input: &str) -> IResult<&str, PhiTypeParameter> {
    map(tuple((parse_identifier, multispace0,opt(parse_inherits))), |(name,_,inherits)| PhiTypeParameter::new(name,inherits))(input)
}
pub fn parse_inherits(input:&str) -> IResult<&str,Vec<(String,Vec<PhiType>)>>{
    map(
        tuple((
            tag(":"),
            multispace1,
            separated_list0(tuple((multispace0, tag(","), multispace0)), tuple((
                parse_identifier,
                opt(parse_type_arguments)
            ))),
            
        )),
        |(_, _, id)| id.iter().map(|(x,y)| (x.clone(),y.clone().unwrap_or(Vec::new()))).collect()
    )(input)
}
pub fn parse_class(input: &str) -> IResult<&str, PhiClass> {
    map(
        tuple((
            tag("class"),
            multispace1,
            parse_identifier,
            opt(parse_type_parameters),
            tag("("),
            parse_class_parameters,
            tag(")"),
            multispace0,
            opt(parse_inherits),
            multispace0,
            tag("{"),
            multispace0,
            separated_list0(multispace0, parse_function),
            multispace0,
            tag("}"),
        )),
        |(_, _, name, type_parameters, _, properties,_,_, inherits, _, _, _, functions, _, _)| {
            PhiClass::new(
                name.clone(),
                type_parameters.unwrap_or(Vec::new()),
                properties,
                inherits.unwrap_or(Vec::new()),
                PhiImpl::new(functions),
            )
        },
    )(input)
}
pub fn parse_trait(input: &str) -> IResult<&str, PhiTrait> {
    map(
        tuple((
            tag("trait"),
            multispace1,
            parse_identifier,
            opt(parse_type_parameters),
            multispace0,
            tag("{"),
            multispace0,
            separated_list0(multispace0, parse_function),
            multispace0,
            tag("}"),
        )),
        |(_,_,name,types,_,_,_,impl_,_,_)| PhiTrait::new(name, types.unwrap_or(Vec::new()),PhiImpl::new(impl_)),
    )(input)
}
pub fn parse_class_parameters(input: &str) -> IResult<&str, Vec<PhiClassParameter>> {
    map(
        separated_list0(
            tuple((multispace0, tag(","), multispace0)),
            parse_class_parameter,
        ),
        |params| params,
    )(input)
}
pub fn parse_class_parameter(input: &str) -> IResult<&str, PhiClassParameter> {
    map(
        tuple((parse_parameter, multispace0, opt(parse_with))),
        |(param, _, with)| PhiClassParameter::new(param, with),
    )(input)
}
pub fn parse_with(input: &str) -> IResult<&str, WithClause> {
    alt((
        map(
            tuple((
                tag("with"),
                multispace0,
                tag("{"),
                parse_identifiers,
                tag("}"),
            )),
            |(_, _, _, ty, _)| WithClause::Select(ty),
        ),
        map(
            tuple((tag("with"), multispace0, tag("{*}"))),
            |(_, _, _)| WithClause::All,
        ),
    ))(input)
}
pub fn parse_parameters(input: &str) -> IResult<&str, Vec<PhiParameter>> {
    map(
        separated_list0(tuple((multispace0, tag(","), multispace0)), parse_parameter),
        |params| params,
    )(input)
}
pub fn parse_parameter(input: &str) -> IResult<&str, PhiParameter> {
    alt((
        map(
            tuple((
                parse_type,
                multispace1,
                parse_identifier,
                multispace0,
                tag("="),
                multispace0,
                parse_expr,
            )),
            |(ty, _, names, _, _, _, default)| {
                PhiParameter::new(names, ty.clone(), Some(default), false)
            },
        ),
        map(
            tuple((parse_type, multispace0, parse_identifier)),
            |(ty, _, names)| PhiParameter::new(names, ty.clone(), None, false),
        ),
    ))(input)
}
pub fn parse_identifiers(input: &str) -> IResult<&str, Vec<String>> {
    map(
        separated_list1(
            tuple((multispace0, tag(","), multispace0)),
            parse_identifier,
        ),
        |names| names,
    )(input)
}
pub fn parse_type(input: &str) -> IResult<&str, PhiType> {
    alt((
        map(
            tuple((tag("ref"), multispace1, parse_type)),
            |(_, _, ty)| PhiType::Ref(PointerData::new(Box::new(ty), AddressType::Stack)),
        ),
        map(tuple((tag("["), tag("]"), parse_type)), |(_, _, type_)| {
            PhiType::Array(Box::new(type_))
        }),
        map(tag("bool"), |_| PhiType::Bool),
        map(tag("byte"), |_| PhiType::Byte),
        map(tag("char"), |_| PhiType::Char),
        map(tag("int"), |_| PhiType::Int),
        map(tag("num"), |_| PhiType::Num),
        map(tag("str"), |_| PhiType::Str),
        map(
            tuple((parse_identifier, opt(parse_type_arguments))),
            |(name, types)| PhiType::Custom(name, types.unwrap_or(vec![])),
        ),
    ))(input)
}
pub fn parse_block(input: &str) -> IResult<&str, PhiBlock> {
    map(
        tuple((
            tag("{"),
            multispace0,
            separated_list0(multispace0, parse_stmt),
            multispace0,
            tag("}"),
        )),
        |(_, _, stmts, _, _)| PhiBlock::new(stmts),
    )(input)
}
pub fn parse_stmt(input: &str) -> IResult<&str, PhiStmt> {
    alt((
        parse_var_stmt,
        parse_const_stmt,
        parse_index_assign_stmt,
        parse_property_assign_stmt,
        parse_assign_stmt,
        parse_throw_stmt,
        parse_return_stmt,
        parse_call_stmt,
        parse_then_stmt,
        parse_if_stmt,
        parse_match_stmt,
        parse_for_stmt,
        parse_break_stmt,
        parse_continue_stmt,
    ))(input)
}
pub fn parse_throw_stmt(input: &str) -> IResult<&str, PhiStmt> {
    alt((
        map(
            tuple((
                tag("throw"),
                multispace1,
                parse_expr,
                multispace1,
                tag("if"),
                multispace0,
                tag("("),
                parse_expr,
                tag(")"),
                multispace0,
                tag(";"),
            )),
            |(_, _, expr1, _, _, _, _, expr2, _, _, _)| PhiStmt::ThrowIf(expr2, expr1),
        ),
        map(
            tuple((tag("throw"), multispace1, parse_expr, multispace0, tag(";"))),
            |(_, _, expr, _, _)| PhiStmt::Throw(expr),
        ),
    ))(input)
}
pub fn parse_break_stmt(input: &str) -> IResult<&str, PhiStmt> {
    map(tuple((tag("break"), multispace0, tag(";"))), |(_, _, _)| {
        PhiStmt::Break
    })(input)
}
pub fn parse_continue_stmt(input: &str) -> IResult<&str, PhiStmt> {
    map(
        tuple((tag("continue"), multispace0, tag(";"))),
        |(_, _, _)| PhiStmt::Continue,
    )(input)
}
pub fn parse_var_stmt(input: &str) -> IResult<&str, PhiStmt> {
    alt((parse_impl_var_stmt,))(input)
}
pub fn parse_assign_stmt(input: &str) -> IResult<&str, PhiStmt> {
    map(
        tuple((
            parse_identifier,
            multispace0,
            tag("="),
            multispace0,
            parse_expr,
            multispace0,
            tag(";"),
        )),
        |(name, _, _, _, expr, _, _)| PhiStmt::Assign(name, expr),
    )(input)
}
pub fn parse_index_assign_stmt(input: &str) -> IResult<&str, PhiStmt> {
    map(
        tuple((
            parse_identifier,
            multispace0,
            tag("["),
            parse_expr,
            tag("]"),
            multispace0,
            tag("="),
            multispace0,
            parse_expr,
            multispace0,
            tag(";"),
        )),
        |(name, _, _, expr1, _, _, _, _, expr2, _, _)| PhiStmt::IndexAssign(name, expr1, expr2),
    )(input)
}
pub fn parse_property_assign_stmt(input: &str) -> IResult<&str, PhiStmt> {
    map(
        tuple((
            parse_identifier,
            multispace0,
            tag("."),
            parse_identifier,
            multispace0,
            tag("="),
            multispace0,
            parse_expr,
            multispace0,
            tag(";"),
        )),
        |(obj_name, _, _, prop_name, _, _, _, expr, _, _)| {
            PhiStmt::PropertyAssign(obj_name, prop_name, expr)
        },
    )(input)
}
pub fn parse_return_stmt(input: &str) -> IResult<&str, PhiStmt> {
    alt((
        map(
            tuple((
                tag("return"),
                multispace0,
                parse_expr,
                multispace0,
                tag(";"),
            )),
            |(_, _, expr, _, _)| PhiStmt::Return(Some(expr)),
        ),
        map(
            tuple((tag("return"), multispace0, tag(";"))),
            |(_, _, _)| PhiStmt::Return(None),
        ),
    ))(input)
}

pub fn parse_impl_var_stmt(input: &str) -> IResult<&str, PhiStmt> {
    map(
        tuple((
            tag("var"),
            multispace1,
            parse_identifier,
            multispace0,
            tag("="),
            multispace0,
            parse_expr,
            multispace0,
            tag(";"),
        )),
        |(_, _, name, _, _, _, expr, _, _)| PhiStmt::VarDecl(name, expr),
    )(input)
}
pub fn parse_const_stmt(input: &str) -> IResult<&str, PhiStmt> {
    map(
        tuple((
            tag("const"),
            multispace1,
            parse_identifier,
            multispace0,
            tag("="),
            multispace0,
            parse_expr,
            multispace0,
            tag(";"),
        )),
        |(_, _, name, _, _, _, expr, _, _)| PhiStmt::ConstDecl(name, expr),
    )(input)
}
pub fn parse_call_stmt(input: &str) -> IResult<&str, PhiStmt> {
    map(
        tuple((parse_call, multispace0, tag(";"))),
        |(call, _, _)| PhiStmt::Eval(call),
    )(input)
}
pub fn parse_then_stmt(input: &str) -> IResult<&str, PhiStmt> {
    map(
        tuple((tag("then"), multispace0, parse_block)),
        |(_, _, block)| PhiStmt::Then(block),
    )(input)
}
pub fn parse_if_stmt(input: &str) -> IResult<&str, PhiStmt> {
    map(
        tuple((
            tag("if"),
            multispace0,
            tag("("),
            multispace0,
            parse_expr,
            multispace0,
            tag(")"),
            multispace0,
            parse_block,
            multispace0,
            separated_list0(multispace0, parse_else_if_stmt),
            multispace0,
            opt(parse_else_stmt),
        )),
        |(_, _, _, _, cond, _, _, _, block, _, branches, _, else_block)| {
            let mut all_branches = vec![(cond, block)];
            all_branches.extend(branches);
            PhiStmt::If(all_branches, else_block)
        },
    )(input)
}
pub fn parse_else_if_stmt(input: &str) -> IResult<&str, (PhiExpr, PhiBlock)> {
    map(
        tuple((
            tag("else"),
            multispace1,
            tag("if"),
            multispace0,
            tag("("),
            multispace0,
            parse_expr,
            multispace0,
            tag(")"),
            multispace0,
            parse_block,
        )),
        |(_, _, _, _, _, _, cond, _, _, _, block)| (cond, block),
    )(input)
}
pub fn parse_else_stmt(input: &str) -> IResult<&str, PhiBlock> {
    map(
        tuple((tag("else"), multispace0, parse_block)),
        |(_, _, block)| block,
    )(input)
}
pub fn parse_match_stmt(input: &str) -> IResult<&str, PhiStmt> {
    map(
        tuple((
            tag("match"),
            multispace0,
            tag("("),
            multispace0,
            parse_expr,
            multispace0,
            tag(")"),
            multispace0,
            tag("{"),
            multispace0,
            separated_list0(multispace0, parse_match_branch),
            multispace0,
            tag("}"),
        )),
        |(_, _, _, _, expr, _, _, _, _, _, cases, _, _)| PhiStmt::Match(expr, cases),
    )(input)
}
pub fn parse_match_branch(
    input: &str,
) -> IResult<&str, (Vec<PhiMatchCase>, Option<PhiExpr>, PhiBlock)> {
    map(
        tuple((
            separated_list1(
                tuple((multispace0, tag("|"), multispace0)),
                parse_match_case,
            ),
            multispace0,
            opt(parse_guard),
            multispace0,
            parse_block,
        )),
        |(pattern, _, guard, _, block)| (pattern, guard, block),
    )(input)
}
pub fn parse_match_case(input: &str) -> IResult<&str, PhiMatchCase> {
    alt((map(
        tuple((tag("is"), multispace1, parse_expr)),
        |(_, _, expr)| PhiMatchCase::Expression(expr),
    ),))(input)
}
pub fn parse_guard(input: &str) -> IResult<&str, PhiExpr> {
    map(
        tuple((
            tag("if"),
            tag("("),
            multispace0,
            parse_expr,
            multispace0,
            tag(")"),
        )),
        |(_, _, _, expr, _, _)| expr,
    )(input)
}
pub fn parse_for_stmt(input: &str) -> IResult<&str, PhiStmt> {
    alt((parse_direct_for_stmt, parse_index_for_stmt))(input)
}
pub fn parse_direct_for_stmt(input: &str) -> IResult<&str, PhiStmt> {
    map(
        tuple((
            tag("for"),
            multispace0,
            tag("("),
            multispace0,
            parse_expr,
            multispace0,
            tag(")"),
            multispace0,
            parse_block,
        )),
        |(_, _, _, _, init, _, _, _, block)| PhiStmt::For(init, block),
    )(input)
}
pub fn parse_index_for_stmt(input: &str) -> IResult<&str, PhiStmt> {
    map(
        tuple((
            tag("for"),
            multispace0,
            tag("("),
            multispace0,
            parse_expr,
            multispace0,
            tag(";"),
            multispace0,
            parse_stmt,
            multispace0,
            tag(")"),
            multispace0,
            parse_block,
        )),
        |(_, _, _, _, init, _, _, _, stmt, _, _, _, block)| {
            PhiStmt::ForIndex(init, Box::new(stmt), block)
        },
    )(input)
}
pub fn parse_expr(input: &str) -> IResult<&str, PhiExpr> {
    alt((
        parse_ternary_expr,
        parse_as_expr,
        parse_binary_expr,
        parse_unary_expr,
        parse_primary_expr,
    ))(input)
}
pub fn parse_as_expr(input: &str) -> IResult<&str, PhiExpr> {
    map(
        tuple((
            parse_primary_expr,
            multispace0,
            tag("as"),
            multispace0,
            parse_type,
        )),
        |(left, _, _, _, type_)| PhiExpr::As(Box::new(left), type_),
    )(input)
}
pub fn parse_unary_expr(input: &str) -> IResult<&str, PhiExpr> {
    alt((map(
        tuple((tag("@"), multispace0, parse_primary_expr)),
        |(_, _, expr)| PhiExpr::Write(Box::new(expr)),
    ),))(input)
}
pub fn parse_ternary_expr(input: &str) -> IResult<&str, PhiExpr> {
    alt((parse_comparison_range_expr, parse_select_expr))(input)
}
pub fn parse_comparison_range_expr(input: &str) -> IResult<&str, PhiExpr> {
    alt((
        map(
            tuple((
                parse_primary_expr,
                multispace0,
                tag("<"),
                multispace0,
                parse_primary_expr,
                multispace0,
                tag("<"),
                multispace0,
                parse_primary_expr,
            )),
            |(left, _, _, _, middle, _, _, _, right)| {
                PhiExpr::And(
                    Box::new(PhiExpr::Lt(Box::new(left), Box::new(middle.clone()))),
                    Box::new(PhiExpr::Lt(Box::new(middle), Box::new(right))),
                )
            },
        ),
        map(
            tuple((
                parse_primary_expr,
                multispace0,
                tag("<"),
                multispace0,
                parse_primary_expr,
                multispace0,
                tag("<="),
                multispace0,
                parse_primary_expr,
            )),
            |(left, _, _, _, middle, _, _, _, right)| {
                PhiExpr::And(
                    Box::new(PhiExpr::Lt(Box::new(left), Box::new(middle.clone()))),
                    Box::new(PhiExpr::Lte(Box::new(middle), Box::new(right))),
                )
            },
        ),
        map(
            tuple((
                parse_primary_expr,
                multispace0,
                tag("<="),
                multispace0,
                parse_primary_expr,
                multispace0,
                tag("<"),
                multispace0,
                parse_primary_expr,
            )),
            |(left, _, _, _, middle, _, _, _, right)| {
                PhiExpr::And(
                    Box::new(PhiExpr::Lte(Box::new(left), Box::new(middle.clone()))),
                    Box::new(PhiExpr::Lt(Box::new(middle), Box::new(right))),
                )
            },
        ),
        map(
            tuple((
                parse_primary_expr,
                multispace0,
                tag("<="),
                multispace0,
                parse_primary_expr,
                multispace0,
                tag("<="),
                multispace0,
                parse_primary_expr,
            )),
            |(left, _, _, _, middle, _, _, _, right)| {
                PhiExpr::And(
                    Box::new(PhiExpr::Lte(Box::new(left), Box::new(middle.clone()))),
                    Box::new(PhiExpr::Lte(Box::new(middle), Box::new(right))),
                )
            },
        ),
    ))(input)
}
pub fn parse_select_expr(input: &str) -> IResult<&str, PhiExpr> {
    map(
        tuple((
            parse_primary_expr,
            multispace0,
            tag("?"),
            multispace0,
            parse_primary_expr,
            multispace0,
            tag(":"),
            multispace0,
            parse_primary_expr,
        )),
        |(cond, _, _, _, then_expr, _, _, _, else_expr)| {
            PhiExpr::Select(Box::new(cond), Box::new(then_expr), Box::new(else_expr))
        },
    )(input)
}
pub fn parse_binary_expr(input: &str) -> IResult<&str, PhiExpr> {
    alt((
        parse_add_expr,
        parse_sub_expr,
        parse_mul_expr,
        parse_div_expr,
        parse_mod_expr,
        parse_min_expr,
        parse_max_expr,
        parse_lte_expr,
        parse_lt_expr,
        parse_gte_expr,
        parse_gt_expr,
        parse_and_expr,
        parse_or_expr,
        parse_eq_expr,
        parse_neq_expr,
        parse_shr_expr,
        parse_shl_expr,
    ))(input)
}
pub fn parse_add_expr(input: &str) -> IResult<&str, PhiExpr> {
    map(
        tuple((
            parse_primary_expr,
            multispace0,
            tag("+"),
            multispace0,
            parse_primary_expr,
        )),
        |(left, _, _, _, right)| PhiExpr::Add(Box::new(left), Box::new(right)),
    )(input)
}
pub fn parse_sub_expr(input: &str) -> IResult<&str, PhiExpr> {
    map(
        tuple((
            parse_primary_expr,
            multispace0,
            tag("-"),
            multispace0,
            parse_primary_expr,
        )),
        |(left, _, _, _, right)| PhiExpr::Sub(Box::new(left), Box::new(right)),
    )(input)
}
pub fn parse_mul_expr(input: &str) -> IResult<&str, PhiExpr> {
    map(
        tuple((
            parse_primary_expr,
            multispace0,
            tag("*"),
            multispace0,
            parse_primary_expr,
        )),
        |(left, _, _, _, right)| PhiExpr::Mul(Box::new(left), Box::new(right)),
    )(input)
}
pub fn parse_div_expr(input: &str) -> IResult<&str, PhiExpr> {
    map(
        tuple((
            parse_primary_expr,
            multispace0,
            tag("/"),
            multispace0,
            parse_primary_expr,
        )),
        |(left, _, _, _, right)| PhiExpr::Div(Box::new(left), Box::new(right)),
    )(input)
}
pub fn parse_mod_expr(input: &str) -> IResult<&str, PhiExpr> {
    map(
        tuple((
            parse_primary_expr,
            multispace0,
            tag("%"),
            multispace0,
            parse_primary_expr,
        )),
        |(left, _, _, _, right)| PhiExpr::Mod(Box::new(left), Box::new(right)),
    )(input)
}
pub fn parse_min_expr(input: &str) -> IResult<&str, PhiExpr> {
    map(
        tuple((
            parse_primary_expr,
            multispace0,
            tag("><"),
            multispace0,
            parse_primary_expr,
        )),
        |(left, _, _, _, right)| PhiExpr::Min(Box::new(left), Box::new(right)),
    )(input)
}
pub fn parse_max_expr(input: &str) -> IResult<&str, PhiExpr> {
    map(
        tuple((
            parse_primary_expr,
            multispace0,
            tag("<>"),
            multispace0,
            parse_primary_expr,
        )),
        |(left, _, _, _, right)| PhiExpr::Max(Box::new(left), Box::new(right)),
    )(input)
}
pub fn parse_lte_expr(input: &str) -> IResult<&str, PhiExpr> {
    map(
        tuple((
            parse_primary_expr,
            multispace0,
            tag("<="),
            multispace0,
            parse_primary_expr,
        )),
        |(left, _, _, _, right)| PhiExpr::Lte(Box::new(left), Box::new(right)),
    )(input)
}
pub fn parse_lt_expr(input: &str) -> IResult<&str, PhiExpr> {
    map(
        tuple((
            parse_primary_expr,
            multispace0,
            tag("<"),
            multispace0,
            parse_primary_expr,
        )),
        |(left, _, _, _, right)| PhiExpr::Lt(Box::new(left), Box::new(right)),
    )(input)
}
pub fn parse_gte_expr(input: &str) -> IResult<&str, PhiExpr> {
    map(
        tuple((
            parse_primary_expr,
            multispace0,
            tag(">="),
            multispace0,
            parse_primary_expr,
        )),
        |(left, _, _, _, right)| PhiExpr::Gte(Box::new(left), Box::new(right)),
    )(input)
}
pub fn parse_gt_expr(input: &str) -> IResult<&str, PhiExpr> {
    map(
        tuple((
            parse_primary_expr,
            multispace0,
            tag(">"),
            multispace0,
            parse_primary_expr,
        )),
        |(left, _, _, _, right)| PhiExpr::Gt(Box::new(left), Box::new(right)),
    )(input)
}
pub fn parse_and_expr(input: &str) -> IResult<&str, PhiExpr> {
    map(
        tuple((
            parse_primary_expr,
            multispace0,
            tag("&&"),
            multispace0,
            parse_primary_expr,
        )),
        |(left, _, _, _, right)| PhiExpr::And(Box::new(left), Box::new(right)),
    )(input)
}
pub fn parse_or_expr(input: &str) -> IResult<&str, PhiExpr> {
    map(
        tuple((
            parse_primary_expr,
            multispace0,
            tag("||"),
            multispace0,
            parse_primary_expr,
        )),
        |(left, _, _, _, right)| PhiExpr::Or(Box::new(left), Box::new(right)),
    )(input)
}
pub fn parse_eq_expr(input: &str) -> IResult<&str, PhiExpr> {
    map(
        tuple((
            parse_primary_expr,
            multispace0,
            tag("=="),
            multispace0,
            parse_primary_expr,
        )),
        |(left, _, _, _, right)| PhiExpr::Eq(Box::new(left), Box::new(right)),
    )(input)
}
pub fn parse_neq_expr(input: &str) -> IResult<&str, PhiExpr> {
    map(
        tuple((
            parse_primary_expr,
            multispace0,
            tag("!="),
            multispace0,
            parse_primary_expr,
        )),
        |(left, _, _, _, right)| PhiExpr::Neq(Box::new(left), Box::new(right)),
    )(input)
}
pub fn parse_shl_expr(input: &str) -> IResult<&str, PhiExpr> {
    map(
        tuple((
            parse_primary_expr,
            multispace0,
            tag("<<"),
            multispace0,
            parse_primary_expr,
        )),
        |(left, _, _, _, right)| PhiExpr::Shl(Box::new(left), Box::new(right)),
    )(input)
}
pub fn parse_shr_expr(input: &str) -> IResult<&str, PhiExpr> {
    map(
        tuple((
            parse_primary_expr,
            multispace0,
            tag(">>"),
            multispace0,
            parse_primary_expr,
        )),
        |(left, _, _, _, right)| PhiExpr::Shr(Box::new(left), Box::new(right)),
    )(input)
}
pub fn parse_primary_expr(input: &str) -> IResult<&str, PhiExpr> {
    alt((
        map(parse_parentheses, |e| e),
        map(parse_array_empty, |e| e),
        map(parse_array, |e| e),
        map(parse_literal, |e| e),
        map(parse_new, |e| e),
        map(parse_call, |e| e),
        map(parse_qualifier, |e| e),
    ))(input)
}
pub fn parse_parentheses(input: &str) -> IResult<&str, PhiExpr> {
    delimited(
        tuple((tag("("), multispace0)),
        parse_expr,
        tuple((multispace0, tag(")"))),
    )(input)
}
pub fn parse_array(input: &str) -> IResult<&str, PhiExpr> {
    map(
        tuple((
            tag("[]"),
            parse_type,
            tag("{"),
            multispace0,
            opt(parse_expression_arguments),
            multispace0,
            tag("}"),
        )),
        |(_, type_, _, _, elements, _, _)| PhiExpr::Array(type_, elements.unwrap_or(vec![])),
    )(input)
}
pub fn parse_array_empty(input: &str) -> IResult<&str, PhiExpr> {
    map(
        tuple((tag("["), parse_expr, tag("]"), parse_type)),
        |(_, elements, _, type_)| PhiExpr::ArrayEmpty(type_, Box::new(elements)),
    )(input)
}
pub fn parse_new(input: &str) -> IResult<&str, PhiExpr> {
    map(
        tuple((
            tag("new"),
            multispace1,
            parse_identifier,
            opt(parse_type_arguments),
            tag("("),
            multispace0,
            parse_expression_arguments,
            multispace0,
            tag(")"),
        )),
        |(_, _, class_name, types, _, _, args, _, _)| {
            PhiExpr::Instance(class_name, types.unwrap_or(vec![]), args)
        },
    )(input)
}
pub fn parse_type_args(input: &str) -> IResult<&str, Vec<PhiType>> {
    map(
        tuple((
            tag("<"),
            multispace0,
            separated_list0(tag(","), parse_type),
            multispace0,
            tag(">"),
        )),
        |(_, _, type_args, _, _)| type_args,
    )(input)
}
pub fn parse_literal(input: &str) -> IResult<&str, PhiExpr> {
    alt((
        parse_bool_literal,
        parse_byte_literal,
        parse_char_literal,
        parse_float_literal,
        parse_int_literal,
        parse_string_literal,
    ))(input)
}
pub fn parse_bool_literal(input: &str) -> IResult<&str, PhiExpr> {
    alt((
        map(tag("true"), |_| PhiExpr::Bool(true)),
        map(tag("false"), |_| PhiExpr::Bool(false)),
    ))(input)
}
pub fn parse_byte_literal(input: &str) -> IResult<&str, PhiExpr> {
    let (input, _) = tag("0x")(input)?;
    let (input, hex_digits) = take_while_m_n(2, 2, |c: char| c.is_ascii_hexdigit())(input)?;
    match u8::from_str_radix(hex_digits, 16) {
        Ok(byte) => Ok((input, PhiExpr::Byte(byte as i8))),
        Err(_) => Err(nom::Err::Error(nom::error::Error::new(
            input,
            nom::error::ErrorKind::Satisfy,
        ))),
    }
}
pub fn parse_char_literal(input: &str) -> IResult<&str, PhiExpr> {
    map(tuple((tag("'"), anychar, tag("'"))), |(_, c, _)| {
        PhiExpr::Char(c)
    })(input)
}
pub fn parse_float_literal(input: &str) -> IResult<&str, PhiExpr> {
    map(
        recognize(tuple((
            nom::character::complete::digit1,
            tag("."),
            nom::character::complete::digit1,
        ))),
        |s: &str| PhiExpr::Num(s.parse::<f64>().unwrap()),
    )(input)
}
pub fn parse_int_literal(input: &str) -> IResult<&str, PhiExpr> {
    map(digit1, |s: &str| PhiExpr::Int(s.parse::<i64>().unwrap()))(input)
}
pub fn parse_string_literal(input: &str) -> IResult<&str, PhiExpr> {
    map(
        delimited(
            tag("\""),
            escaped(
                is_not("\\\""),
                '\\',
                alt((
                    value("\\", tag("\\")),
                    value("\"", tag("\"")),
                    value("\n", tag("n")),
                    value("\t", tag("t")),
                    value("\r", tag("r")),
                    value("\0", tag("0")),
                )),
            ),
            tag("\""),
        ),
        |s: &str| PhiExpr::String(s.to_string()),
    )(input)
}
pub fn parse_qualifier(input: &str) -> IResult<&str, PhiExpr> {
    alt((
        map(tuple((parse_identifier, tag("..."))), |(obj, _)| {
            PhiExpr::LenQualifier(obj)
        }),
        map(
            tuple((parse_identifier, tag("["), parse_expr, tag("]"))),
            |(obj, _, field, _)| PhiExpr::IndexQualifier(obj, Box::new(field)),
        ),
        map(
            tuple((parse_identifier, tag("."), parse_identifier)),
            |(obj, _, field)| PhiExpr::PropertyQualifier(obj, field),
        ),
        map(
            tuple((tag("ref"), multispace1, parse_identifier)),
            |(_, _, name)| PhiExpr::RefQualifier(name),
        ),
        map(
            tuple((tag("get"), multispace1, parse_identifier)),
            |(_, _, name)| PhiExpr::DeRefQualifier(name),
        ),
        map(parse_identifier, |name| PhiExpr::Qualifier(name)),
    ))(input)
}
pub fn parse_call(input: &str) -> IResult<&str, PhiExpr> {
    alt((parse_direct_call, parse_object_call))(input)
}
pub fn parse_direct_call(input: &str) -> IResult<&str, PhiExpr> {
    map(
        tuple((
            parse_identifier,
            opt(parse_type_args),
            tag("("),
            multispace0,
            parse_arguments,
            multispace0,
            tag(")"),
        )),
        |(name, types, _, _, args, _, _)| PhiExpr::Call(name, types.unwrap_or(vec![]), args),
    )(input)
}
pub fn parse_object_call(input: &str) -> IResult<&str, PhiExpr> {
    map(
        tuple((
            parse_identifier,
            multispace0,
            tag("."),
            multispace0,
            parse_identifier,
            opt(parse_type_args),
            tag("("),
            multispace0,
            parse_arguments,
            multispace0,
            tag(")"),
        )),
        |(obj, _, _, _, method, types, _, _, args, _, _)| {
            PhiExpr::CallVirtual(obj, method, types.unwrap_or_default(), args)
        },
    )(input)
}
pub fn parse_expression_arguments(input: &str) -> IResult<&str, Vec<PhiExpr>> {
    separated_list0(tuple((multispace0, tag(","), multispace0)), parse_expr)(input)
}
pub fn parse_arguments(input: &str) -> IResult<&str, Vec<PhiArg>> {
    separated_list0(tuple((multispace0, tag(","), multispace0)), parse_argument)(input)
}
pub fn parse_argument(input: &str) -> IResult<&str, PhiArg> {
    alt((
        map(
            tuple((
                tag("var"),
                multispace1,
                tag("ref"),
                multispace1,
                parse_identifier,
            )),
            |(_, _, _, _, name)| PhiArg::VarRef(name),
        ),
        map(parse_expr, |expr| PhiArg::Expr(expr)),
    ))(input)
}
