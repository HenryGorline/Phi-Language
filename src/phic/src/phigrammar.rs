use crate::compiler::phi_module::{PhiDecl, PhiModule};
use crate::expr::phi_expr::PhiExpr;
use crate::func::phi_func::{PhiFunc, PhiFuncType};
use crate::object::phi_class::PhiClass;
use crate::object::phi_enum::PhiEnum;
use crate::object::phi_impl::PhiImpl;
use crate::object::phi_object::PhiObject;
use crate::object::phi_trait::PhiTrait;
use crate::stmt::phi_block::PhiBlock;
use crate::stmt::phi_stmt::{PhiMatchCase, PhiStmt};
use crate::sym::phi_parameter::PhiParameter;
use crate::types::phi_type::PhiType;
use crate::types::pointer_data::{AddressType, PointerData};
use nom::IResult;
use nom::branch::alt;
use nom::bytes::complete::{escaped, is_not, tag};
use nom::character::complete::{alpha1, alphanumeric1, anychar, digit1, multispace0, multispace1};
use nom::combinator::{map, opt, recognize, value};
use nom::multi::{many0, separated_list0, separated_list1};
use nom::sequence::{delimited, tuple};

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
        map(parse_class, |class| PhiDecl::Class(class)),
        map(parse_enum, |en| PhiDecl::Enum(en)),
        map(parse_trait, |tr| PhiDecl::Trait(tr)),
    ))(code)
}
pub fn parse_function(input: &str) -> IResult<&str, PhiFunc> {
    map(
        tuple((
            tag("fun"),
            multispace1,
            parse_identifier,
            tag("("),
            parse_parameters,
            tag(")"),
            multispace0,
            opt(parse_type),
            multispace0,
            parse_block,
        )),
        |(_, _, name, _, params, _, _, return_type, _, block)| {
            PhiFunc::new(name, params, return_type.unwrap_or(PhiType::Void),  block,PhiFuncType::Default)
        },
    )(input)
}
pub fn parse_object_function(input: &str) -> IResult<&str, PhiFunc> {
    alt((
        map(
            tuple((
                opt(parse_function_modifier),
                multispace0,
                tag("fun"),
                multispace1,
                parse_identifier,
                tag("("),
                parse_parameters,
                tag(")"),
                multispace0,
                opt(parse_type),
                multispace0,
                parse_block,
            )),
            |(modifier, _, _, _, name, _, params, _, _, return_type, _, block)| {
                PhiFunc::new(name, params, return_type.unwrap_or(PhiType::Void), block, modifier.unwrap_or(PhiFuncType::Default))
            },
        ),
        map(
            tuple((
                tag("virtual"),
                multispace0,
                tag("fun"),
                multispace1,
                parse_identifier,
                tag("("),
                parse_parameters,
                tag(")"),
                multispace0,
                opt(parse_type),
                multispace0,
                tag(";"),
            )),
            |(modifier, _, _, _, name, _, params, _, _, return_type, _, _)| {
                PhiFunc::new(name, params, return_type.clone().unwrap_or(PhiType::Void), PhiBlock::new(vec![PhiStmt::Return(return_type.unwrap_or(PhiType::Void).default().unwrap())]), PhiFuncType::Virtual)
            },
        )
    ))(input)
}
pub fn parse_function_modifier(input:&str) -> IResult<&str, PhiFuncType>{
    alt((
        map(tag("virtual"),|_|PhiFuncType::Virtual),
    ))(input)
}
pub fn parse_class(input: &str) -> IResult<&str, PhiClass> {
    map(
        tuple((
            tag("class"),
            multispace1,
            parse_identifier,
            tag("("),
            parse_parameters,
            tag(")"),
            multispace0,
            opt(parse_parent_class),
            multispace0,
            opt(parse_implementor),
            multispace0,
            tag("{"),
            multispace0,
            separated_list0(multispace0, parse_object_function),
            multispace0,
            tag("}"),
        )),
        |(_, _, name, _, parameters, _, _, inherits, _, implementor, _, _, _, functions, _, _)| {
            PhiClass::new(
                name,
                PhiObject::new(parameters, inherits, PhiImpl::new(functions)),
                implementor.unwrap_or(vec![]),
            )
        },
    )(input)
}
pub fn parse_parent_class(input: &str) -> IResult<&str, (String, Vec<PhiExpr>)> {
    map(
        tuple((
            tag("inherits"),
            multispace1,
            parse_identifier,
            multispace0,
            tag("("),
            multispace0,
            parse_arguments,
            multispace0,
            tag(")"),
        )),
        |(_, _, name, _, _, _, args, _, _)| (name, args),
    )(input)
}
pub fn parse_enum(input: &str) -> IResult<&str, PhiEnum> {
    map(
        tuple((
            tag("enum"),
            multispace1,
            parse_identifier,
            tag("("),
            parse_parameters,
            tag(")"),
            multispace0,
            opt(parse_implementor),
            multispace0,
            tag("{"),
            multispace0,
            separated_list0(multispace0, parse_function),
            multispace0,
            tag("}"),
        )),
        |(_, _, name, _, parameters, _, _, implementor, _, _, _, functions, _, _)| {
            PhiEnum::new(
                name,
                PhiObject::new(parameters, None, PhiImpl::new(functions)),
                implementor.unwrap_or(vec![]),
            )
        },
    )(input)
}
pub fn parse_implementor(input: &str) -> IResult<&str, Vec<String>> {
    map(
        tuple((
            tag("implements"),
            multispace1,
            separated_list0(
                tuple((multispace0, tag(","), multispace0)),
                parse_identifier,
            ),
        )),
        |(_, _, name)| name,
    )(input)
}
pub fn parse_trait(input: &str) -> IResult<&str, PhiTrait> {
    map(
        tuple((
            tag("trait"),
            multispace1,
            parse_identifier,
            multispace0,
            tag("{"),
            multispace0,
            separated_list0(multispace0, parse_function),
            multispace0,
            tag("}"),
        )),
        |(_, _, name, _, _, _, functions, _, _)| PhiTrait::new(name, PhiImpl::new(functions)),
    )(input)
}
pub fn parse_parameters(input: &str) -> IResult<&str, Vec<PhiParameter>> {
    separated_list0(tuple((multispace0, tag(","), multispace0)), parse_parameter)(input)
}
pub fn parse_parameter(input: &str) -> IResult<&str, PhiParameter> {
    map(
        tuple((parse_type, multispace0, parse_identifier)),
        |(ty, _, name)| PhiParameter::new(name, ty, false, None),
    )(input)
}
pub fn parse_type(input: &str) -> IResult<&str, PhiType> {
    alt((
        map(
            tuple((tag("ref"), multispace1, parse_type)),
            |(_, _, ty)| PhiType::Ref(PointerData::new(Box::new(ty), AddressType::Stack)),
        ),
        map(tag("bool"), |_| PhiType::Bool),
        map(tag("char"), |_| PhiType::Char),
        map(tag("int"), |_| PhiType::Int),
        map(tag("num"), |_| PhiType::Float),
        map(tag("str"), |_| PhiType::Str),
        map(parse_identifier, |name| PhiType::Custom(name)),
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
    map(
        tuple((tag("throw"), multispace1, parse_expr, multispace0, tag(";"))),
        |(_, _, expr, _, _)| PhiStmt::Throw(expr),
    )(input)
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
pub fn parse_property_assign_stmt(input: &str) -> IResult<&str, PhiStmt> {
    map(
        tuple((
            parse_identifier,
            multispace0,
            tag("."),
            multispace0,
            parse_identifier,
            multispace0,
            tag("="),
            multispace0,
            parse_expr,
            multispace0,
            tag(";"),
        )),
        |(name, _, _, _, field, _, _, _, expr, _, _)| PhiStmt::PropertyAssign(name, field, expr),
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
    alt((
        map(
            tuple((
                tag("is"),
                multispace1,
                parse_type,
                multispace1,
                parse_identifier,
            )),
            |(_, _, type_, _, name)| PhiMatchCase::TypePattern(type_, name),
        ),
        map(
            tuple((tag("is"), multispace1, parse_expr)),
            |(_, _, expr)| PhiMatchCase::Expression(expr),
        ),
    ))(input)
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
        parse_binary_expr,
        parse_unary_expr,
        parse_primary_expr,
    ))(input)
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
    map(tuple((
        parse_primary_expr,
        multispace0,
        tag("?"),
        multispace0,
        parse_primary_expr,
        multispace0,
        tag(":"),
        multispace0,
        parse_primary_expr,
    )), |(cond, _, _, _, then_expr, _, _, _, else_expr)| {
        PhiExpr::Select(Box::new(cond), Box::new(then_expr), Box::new(else_expr))
    })(input)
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
pub fn parse_primary_expr(input: &str) -> IResult<&str, PhiExpr> {
    alt((
        map(parse_literal, |e| e),
        map(parse_new, |e| e),
        map(parse_call, |e| e),
        map(parse_qualifier, |e| e),
    ))(input)
}
pub fn parse_new(input: &str) -> IResult<&str, PhiExpr> {
    map(
        tuple((
            tag("new"),
            multispace1,
            parse_identifier,
            tag("("),
            multispace0,
            parse_arguments,
            multispace0,
            tag(")"),
        )),
        |(_, _, class_name, _, _, args, _, _)| PhiExpr::Instance(class_name, args),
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
        |s: &str| PhiExpr::Float(s.parse::<f64>().unwrap()),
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
        map(
            tuple((parse_identifier, tag("."), parse_identifier)),
            |(obj, _, field)| PhiExpr::PropertyQualifier(obj, field),
        ),
        map(
            tuple((tag("ref"), multispace1, parse_identifier)),
            |(_, _, name)| PhiExpr::RefQualifier(name),
        ),
        map(tuple((tag("*"), parse_identifier)), |(_, name)| {
            PhiExpr::DeRefQualifier(name)
        }),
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
            multispace0,
            tag("("),
            multispace0,
            parse_arguments,
            multispace0,
            tag(")"),
        )),
        |(name, _, _, _, args, _, _)| PhiExpr::Call(name, args),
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
            multispace0,
            tag("("),
            multispace0,
            parse_arguments,
            multispace0,
            tag(")"),
        )),
        |(obj, _, _, _, method, _, _, _, args, _, _)| PhiExpr::CallVirtual(obj, method, args),
    )(input)
}
pub fn parse_arguments(input: &str) -> IResult<&str, Vec<PhiExpr>> {
    separated_list0(tuple((multispace0, tag(","), multispace0)), parse_expr)(input)
}
