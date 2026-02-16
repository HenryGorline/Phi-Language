use crate::compiler::phi_module::PhiDecl;
use crate::expr::phi_arg::PhiArg;
use crate::expr::phi_expr::PhiExpr;
use crate::func::phi_constructor::PhiConstructor;
use crate::func::phi_func::{PhiFunc, PhiFuncType};
use crate::object::phi_class::PhiClass;
use crate::object::phi_component::PhiComponent;
use crate::object::phi_enum::{PhiEnum, PhiEnumVariant};
use crate::object::phi_impl::PhiImpl;
use crate::object::phi_trait::PhiTrait;
use crate::stmt::phi_block::PhiBlock;
use crate::stmt::phi_stmt::{PhiMatchCase, PhiStmt};
use crate::sym::phi_parameter::PhiParameter;
use crate::types::phi_type::PhiType;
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
            parse_module_identifier,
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
pub fn parse_module_identifier(code: &str) -> IResult<&str, String> { 
    separated_list1(tuple((multispace0, tag("."), multispace0)), parse_identifier)(code).map(|(next_input, identifiers)| (next_input, identifiers.join(".")))
}
pub fn parse_module_decl(code: &str) -> IResult<&str, PhiDecl> {
    alt((
        map(parse_function, |fun| PhiDecl::Func(fun)),
        map(parse_class, |class| PhiDecl::Class(class)),
        map(parse_enum, |class| PhiDecl::Enum(class)),
    ))(code)
}
pub fn parse_types(input: &str) -> IResult<&str, Vec<PhiType>> {
    map(
        separated_list1(tuple((multispace0, tag(","), multispace0)), parse_type),
        |types| types,
    )(input)
}
pub fn parse_function(input: &str) -> IResult<&str, PhiFunc> {
    map(
        tuple((
            tag("func"),
            multispace1,
            parse_identifier,
            opt(parse_components),
            tag("("),
            parse_parameters,
            tag(")"),
            multispace0,
            opt(parse_type),
            multispace0,
            parse_block,
        )),
        |(_, _, name,components, _, params, _, _, return_type, _, block)| {
            PhiFunc::new(
                name,
                components.unwrap_or(vec![]),
                params,
                return_type.unwrap_or(PhiType::Void),
                block,
                PhiFuncType::Default,
            )
        },
    )(input)
}
pub fn parse_class(input: &str) -> IResult<&str, PhiClass> {
    map(
        tuple((
            tag("class"),
            multispace1,
            parse_identifier,
            opt(parse_components),
            tag("("),
            parse_parameters,
            tag(")"),
            multispace0,
            parse_impl,
        )),
        |(_, _, name, components, _, params, _, _, impl_)| PhiClass::new(name, components.unwrap_or(vec![]), params, impl_),
    )(input)
}
pub fn parse_constructor(input: &str) -> IResult<&str, PhiConstructor> {
    map(
        tuple((
            tag("new"),
            tag("("),
            parse_parameters,
            tag(")"),
            multispace0,
            parse_block,
        )),
        |(_, _, parameters, _, _, block)| PhiConstructor::new(parameters, block),
    )(input)
}
pub fn parse_enum(input: &str) -> IResult<&str, PhiEnum> {
    map(
        tuple((
            tag("enum"),
            multispace1,
            parse_identifier,
            tag("("),
            parse_enum_variants,
            tag(")"),
            multispace0,
            parse_impl,
        )),
        |(_, _, name, _, params, _, _, impl_)| PhiEnum::new(name, params, impl_),
    )(input)
}
pub fn parse_enum_variants(input: &str) -> IResult<&str, Vec<PhiEnumVariant>> {
    separated_list1(tuple((multispace0, tag(","), multispace0)), parse_enum_variant)(input)
}
pub fn parse_enum_variant(input: &str) -> IResult<&str, PhiEnumVariant> {
    map(
        tuple((parse_identifier, tag("("), parse_types, tag(")"))),
        |(name, _, parameters, _)| PhiEnumVariant::new(name, parameters),
    )(input)
}
pub fn parse_trait(input: &str) -> IResult<&str, PhiTrait> {
    map(
        tuple((tag("trait"), multispace1, parse_identifier, multispace0, tag("{"), multispace0, tag("}"))),
        |(_, _, name, _, _, _, _)| PhiTrait::new(name),
    )(input)
}
pub fn parse_impl(input: &str) -> IResult<&str, PhiImpl> {
    map(
        tuple((
            tag("{"),
            multispace0,
            separated_list0(multispace0, parse_constructor),
            multispace0,
            separated_list0(multispace0, parse_function),
            multispace0,
            tag("}"),
        )),
        |(_, _, constructors, _, functions, _, _)| PhiImpl::new(constructors, functions),
    )(input)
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
                opt(tuple((tag("const"), multispace0))),
                parse_type,
                multispace1,
                parse_identifier,
                multispace0,
                tag("="),
                multispace0,
                parse_expr,
            )),
            |(const_, ty, _, name, _, _, _, default)| {
                PhiParameter::new(name, ty.clone(), const_.is_none(), Some(default))
            },
        ),
        map(
            tuple((
                opt(tuple((tag("const"), multispace0))),
                parse_type,
                multispace0,
                parse_identifier,
            )),
            |(opt, ty, _, names)| PhiParameter::new(names, ty.clone(), opt.is_none(), None),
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
            |(_, _, ty)| PhiType::Ref(Box::new(ty)),
        ),
        map(tuple((tag("&"), parse_type)), |(_, ty)| {
            PhiType::Ptr(Box::new(ty))
        }),
        map(tuple((tag("[&]"), parse_type)), |(_, ty)| {
            PhiType::Span(Box::new(ty))
        }),
        map(tuple((tag("class"), multispace1, parse_identifier,opt(parse_type_args))), |(_, _, name, args)| PhiType::Class(name, args.unwrap_or(vec![]))),
        map(tuple((tag("enum"), multispace1, parse_identifier)), |(_, _, name)| PhiType::Enum(name)),
        map(tag("bool"), |_| PhiType::Bool),
        map(tag("char"), |_| PhiType::Char),
        map(tag("float32"), |_| PhiType::Float32),
        map(tag("float64"), |_| PhiType::Float64),
        map(tag("int8"), |_| PhiType::Int8),
        map(tag("int16"), |_| PhiType::Int16),
        map(tag("int32"), |_| PhiType::Int32),
        map(tag("int64"), |_| PhiType::Int64),
        map(tag("string"), |_| PhiType::Str),
        map(parse_identifier, |name| PhiType::Generic(name)),

    ))(input)
}
pub fn parse_components(input: &str) -> IResult<&str, Vec<PhiComponent>> {
    map(
        tuple((
            tag("<"),
            multispace0,
            separated_list1(tuple((multispace0, tag(","), multispace0)), parse_type_parameter),
            multispace0,
            tag(">"),
        )),
        |(_, _, params, _, _)| params,
    )(input)
}
pub fn parse_type_parameter(input: &str) -> IResult<&str, PhiComponent> {
    map(
        tuple((tag("type"), multispace1, parse_identifier)),
        |(_, _, name)| PhiComponent::Type(name),
    )(input)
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
        |(_, _, stmts, _, _)| PhiBlock::new(stmts.iter().flatten().cloned().collect()),
    )(input)
}
pub fn parse_stmt(input: &str) -> IResult<&str, Vec<PhiStmt>> {
    alt((
        parse_symbol_stmt,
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
pub fn parse_symbol_stmt(input: &str) -> IResult<&str, Vec<PhiStmt>> {
    alt((
        parse_var_stmt,
        parse_delete_stmt,
        parse_const_stmt,
        parse_property_assign_stmt,
        parse_ptr_assign_stmt,
        parse_offset_assign_stmt,
        parse_assign_stmt,
    ))(input)
}
pub fn parse_delete_stmt(input: &str) -> IResult<&str, Vec<PhiStmt>> {
    map(
        tuple((
            tag("delete"),
            multispace1,
            parse_expr,
            multispace0,
            tag(";"),
        )),
        |(_, _, expr, _, _)| vec![PhiStmt::Delete(expr)],
    )(input)
}
pub fn parse_ptr_assign_stmt(input: &str) -> IResult<&str, Vec<PhiStmt>> {
    map(
        tuple((
            tag("*"),
            parse_identifier,
            multispace0,
            tag("="),
            multispace0,
            parse_expr,
            multispace0,
            tag(";"),

        )),
        |(_, name, _, _, _, expr, _, _)| vec![PhiStmt::PtrAssign(name, expr)],
    )(input)
}
pub fn parse_throw_stmt(input: &str) -> IResult<&str, Vec<PhiStmt>> {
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
            |(_, _, expr1, _, _, _, _, expr2, _, _, _)| vec![PhiStmt::ThrowIf(expr2, expr1)],
        ),
        map(
            tuple((tag("throw"), multispace1, parse_expr, multispace0, tag(";"))),
            |(_, _, expr, _, _)| vec![PhiStmt::Throw(expr)],
        ),
    ))(input)
}
pub fn parse_break_stmt(input: &str) -> IResult<&str, Vec<PhiStmt>> {
    map(tuple((tag("break"), multispace0, tag(";"))), |(_, _, _)| {
        vec![PhiStmt::Break]
    })(input)
}
pub fn parse_continue_stmt(input: &str) -> IResult<&str, Vec<PhiStmt>> {
    map(
        tuple((tag("continue"), multispace0, tag(";"))),
        |(_, _, _)| vec![PhiStmt::Continue],
    )(input)
}
pub fn parse_var_stmt(input: &str) -> IResult<&str, Vec<PhiStmt>> {
    map(
        tuple((
            tag("var"),
            multispace1,
            parse_identifiers,
            multispace0,
            tag("="),
            multispace0,
            parse_expr,
            multispace0,
            tag(";"),
        )),
        |(_, _, names, _, _, _, expr, _, _)| {
            names
                .into_iter()
                .map(|name| PhiStmt::VarDecl(name, expr.clone()))
                .collect()
        },
    )(input)
}

pub fn parse_assign_stmt(input: &str) -> IResult<&str, Vec<PhiStmt>> {
    map(
        tuple((
            parse_identifiers,
            multispace0,
            tag("="),
            multispace0,
            parse_expr,
            multispace0,
            tag(";"),
        )),
        |(names, _, _, _, expr, _, _)| {
            names
                .into_iter()
                .map(|name| PhiStmt::Assign(name, expr.clone()))
                .collect()
        },
    )(input)
}
pub fn parse_offset_assign_stmt(input: &str) -> IResult<&str, Vec<PhiStmt>> {
    map(
        tuple((
            parse_identifier,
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
        |(name, _, offset, _, _, _, _, expr, _, _)| {
            vec![PhiStmt::OffsetAssign(name, offset, expr)]
        },
    )(input)
}
pub fn parse_property_assign_stmt(input: &str) -> IResult<&str, Vec<PhiStmt>> {
    map(
        tuple((
            parse_identifier,
            tag("."),
            parse_identifier,
            multispace0,
            tag("="),
            multispace0,
            parse_expr,
            multispace0,
            tag(";"),
        )),
        |(qualifier, _, name, _, _, _, expr, _, _)| {
            vec![PhiStmt::PropertyAssign(qualifier, name, expr)]
        },
    )(input)
}
pub fn parse_return_stmt(input: &str) -> IResult<&str, Vec<PhiStmt>> {
    alt((
        map(
            tuple((
                tag("return"),
                multispace0,
                parse_expr,
                multispace0,
                tag(";"),
            )),
            |(_, _, expr, _, _)| vec![PhiStmt::Return(Some(expr))],
        ),
        map(
            tuple((tag("return"), multispace0, tag(";"))),
            |(_, _, _)| vec![PhiStmt::Return(None)],
        ),
    ))(input)
}

pub fn parse_const_stmt(input: &str) -> IResult<&str, Vec<PhiStmt>> {
    map(
        tuple((
            tag("const"),
            multispace1,
            parse_identifiers,
            multispace0,
            tag("="),
            multispace0,
            parse_expr,
            multispace0,
            tag(";"),
        )),
        |(_, _, name, _, _, _, expr, _, _)| {
            name.into_iter()
                .map(|n| PhiStmt::ConstDecl(n, expr.clone()))
                .collect()
        },
    )(input)
}
pub fn parse_call_stmt(input: &str) -> IResult<&str, Vec<PhiStmt>> {
    map(
        tuple((parse_call, multispace0, tag(";"))),
        |(call, _, _)| vec![PhiStmt::Eval(call)],
    )(input)
}
pub fn parse_then_stmt(input: &str) -> IResult<&str, Vec<PhiStmt>> {
    map(
        tuple((tag("then"), multispace0, parse_block)),
        |(_, _, block)| vec![PhiStmt::Then(block)],
    )(input)
}
pub fn parse_if_stmt(input: &str) -> IResult<&str, Vec<PhiStmt>> {
    map(
        tuple((
            tag("if"),
            multispace0,
            tag("("),
            opt(parse_symbol_stmt),
            multispace0,
            parse_expr,
            tag(")"),
            multispace0,
            parse_block,
            multispace0,
            separated_list0(multispace0, parse_else_if_stmt),
            multispace0,
            opt(parse_else_stmt),
        )),
        |(_, _, _, init, _, cond, _, _, block, _, branches, _, else_block)| {
            let mut all_branches = vec![(cond, block)];
            all_branches.extend(branches);
            vec![PhiStmt::If(
                init.unwrap_or(vec![]),
                all_branches,
                else_block,
            )]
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
pub fn parse_match_stmt(input: &str) -> IResult<&str, Vec<PhiStmt>> {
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
        |(_, _, _, _, expr, _, _, _, _, _, cases, _, _)| vec![PhiStmt::Match(expr, cases)],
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
        tuple((tag("case"), multispace1, parse_identifier, tag("."), parse_identifier, tag("("), parse_identifiers, tag(")"))),
        |(_,_,name, _, variant_name, _, field_names, _)| PhiMatchCase::EnumMatch(name, variant_name, field_names),
    ),map(
        tuple((tag("case"), multispace1, parse_expr)),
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
pub fn parse_for_stmt(input: &str) -> IResult<&str, Vec<PhiStmt>> {
    alt((parse_direct_for_stmt, parse_index_for_stmt))(input)
}
pub fn parse_direct_for_stmt(input: &str) -> IResult<&str, Vec<PhiStmt>> {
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
        |(_, _, _, _, init, _, _, _, block)| vec![PhiStmt::For(init, block)],
    )(input)
}
pub fn parse_index_for_stmt(input: &str) -> IResult<&str, Vec<PhiStmt>> {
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
            vec![PhiStmt::ForIndex(init, Box::new(stmt[0].clone()), block)]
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
    alt((
        map(
            tuple((tag("&new"), multispace1, parse_type)),
            |(_, _, type_)| PhiExpr::New(type_),
        ),
        map(
            tuple((tag("&new"), multispace1, parse_primary_expr)),
            |(_, _, type_)| PhiExpr::NewWrite(Box::new(type_)),
        ),
        map(
            tuple((tag("&new"), multispace1, tag("["),parse_type,tag(";"),parse_expr,tag("]"))),
            |(_, _, _, type_, _, expr, _)| PhiExpr::NewSized(type_, Box::new(expr)),
        ),
        map(
            tuple((tag("-"), multispace0, parse_primary_expr)),
            |(_, _, expr)| PhiExpr::Neg(Box::new(expr)),
        ),
        map(
            tuple((parse_int, multispace0, tag("as"), multispace0, parse_type)),
            |(value, _, _, _, type_)| PhiExpr::As(type_, value),
        ),
        map(
            tuple((tag("@"), multispace0, parse_primary_expr)),
            |(_, _, expr)| PhiExpr::Write(Box::new(expr)),
        ),
    ))(input)
}
pub fn parse_int(input: &str) -> IResult<&str, i64> {
    map(
        digit1,
        |digit_str: &str| digit_str.parse::<i64>().unwrap(),
    )(input)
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
        map(parse_span, |e| e),
        map(parse_literal, |e| e),
        map(parse_enum_initialize, |e| e),
        map(parse_class_initialize, |e| e),
        map(parse_construct, |e| e),
        map(parse_call, |e| e),
        map(parse_qualifier, |e| e),
    ))(input)
}
pub fn parse_class_initialize(input: &str) -> IResult<&str, PhiExpr> {
    map(
        tuple((
            parse_identifier,
            opt(parse_type_args),
            tag("{"),
            multispace0,
            parse_expressions,
            multispace0,
            tag("}"),
        )),
        |(name, type_args, _, _, expr, _, _)| PhiExpr::Initialize(name, type_args.unwrap_or(vec![]), expr),
    )(input)
}
pub fn parse_enum_initialize(input: &str) -> IResult<&str, PhiExpr> {
    map(
        tuple((
            parse_identifier,
            tag("."),
            parse_identifier,
            tag("{"),
            multispace0,
            parse_expressions,
            multispace0,
            tag("}"),
        )),
        |(enum_name, _, variant_name, _, _, expr, _, _)| {
            PhiExpr::EnumInitialize(enum_name, variant_name, expr)
        },
    )(input)
}
pub fn parse_construct(input: &str) -> IResult<&str, PhiExpr> {
        map(
            tuple((
            tag("new"),
            multispace1,
            parse_identifier,
            opt(parse_type_args),
            tag("("),
            multispace0,
            parse_expressions,
            multispace0,
            tag(")"),
        )),
        |(_, _, identifier, type_args, _, _, expr, _, _)| PhiExpr::Construct(identifier, type_args.unwrap_or(vec![]), expr),
    )(input)
}
pub fn parse_parentheses(input: &str) -> IResult<&str, PhiExpr> {
    delimited(
        tuple((tag("("), multispace0)),
        parse_expr,
        tuple((multispace0, tag(")"))),
    )(input)
}
pub fn parse_span(input: &str) -> IResult<&str, PhiExpr> {
    map(
        tuple((
            tag("&["),
            multispace0,
            opt(parse_expressions),
            multispace0,
            tag("]"),
        )),
        |( _, _, elements, _, _)| PhiExpr::Span(elements.unwrap_or(vec![])),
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
    alt((
        map(
            tuple((tag("'"), tag("\\"), anychar, tag("'"))),
            |(_, _, escaped_char, _)| {
                let c = match escaped_char {
                    'n' => '\n',
                    't' => '\t',
                    'r' => '\r',
                    '\\' => '\\',
                    '\'' => '\'',
                    '0' => '\0',
                    _ => escaped_char,
                };
                PhiExpr::Char(c)
            },
        ),
        map(tuple((tag("'"), anychar, tag("'"))), |(_, c, _)| {
            PhiExpr::Char(c)
        }),
    ))(input)
}
pub fn parse_float_literal(input: &str) -> IResult<&str, PhiExpr> {
    map(
        recognize(tuple((
            nom::character::complete::digit1,
            tag("."),
            nom::character::complete::digit1,
        ))),
        |s: &str| PhiExpr::Float64(s.parse::<f64>().unwrap()),
    )(input)
}
pub fn parse_int_literal(input: &str) -> IResult<&str, PhiExpr> {
    map(digit1, |s: &str| PhiExpr::Int64(s.parse::<i64>().unwrap()))(input)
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
        |s: &str| {
            let mut char_exprs = vec![];
            for c in s.chars() {
                char_exprs.push(PhiExpr::Char(c));
            }
            char_exprs.push(PhiExpr::Char('\0'));
            PhiExpr::Initialize("String".to_string(),vec![], vec![PhiExpr::Span(char_exprs)])
        },
    )(input)
}
pub fn parse_qualifier(input: &str) -> IResult<&str, PhiExpr> {
    alt((
        map(
            tuple((parse_identifier, tag("."), parse_identifier)),
            |(obj, _, fields)| PhiExpr::PropertyQualifier(obj, fields),
        ),
        map(
            tuple((parse_identifier, tag("["), parse_expr, tag("]"))),
            |(obj, _, index, _)| PhiExpr::OffsetQualifier(obj, Box::new(index)),
        ),
        map(
            tuple((tag("ref"), multispace1, parse_identifier)),
            |(_, _, name)| PhiExpr::RefQualifier(name),
        ),
        map(tuple((tag("&"), parse_identifier)), |(_, name)| {
            PhiExpr::PtrQualifier(name)
        }),
        map(tuple((tag("*"), parse_identifier)), |(_, name)| {
            PhiExpr::DeRefQualifier(name)
        }),
        map(parse_identifier, |name| PhiExpr::Qualifier(name)),
    ))(input)
}
pub fn parse_call(input: &str) -> IResult<&str, PhiExpr> {
    alt((parse_direct_call, parse_obj_call))(input)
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
        |(name,types, _, _, args, _, _)| PhiExpr::Call(name, types.unwrap_or(vec![]), args),
    )(input)
}
pub fn parse_obj_call(input: &str) -> IResult<&str, PhiExpr> {
    map(
        tuple((
            parse_identifier,
            tag("."),
            parse_identifier,
            tag("("),
            multispace0,
            parse_arguments,
            multispace0,
            tag(")"),
        )),
        |(obj, _, name, _, _, args, _, _)| PhiExpr::CallVirtual(obj, name, args),
    )(input)
}
pub fn parse_expressions(input: &str) -> IResult<&str, Vec<PhiExpr>> {
    separated_list0(tuple((multispace0, tag(","), multispace0)), parse_expr)(input)
}
pub fn parse_arguments(input: &str) -> IResult<&str, Vec<PhiArg>> {
    separated_list0(tuple((multispace0, tag(","), multispace0)), parse_argument)(input)
}
pub fn parse_argument(input: &str) -> IResult<&str, PhiArg> {
    alt((
        map(
            tuple((tag("var"), multispace1, parse_identifier)),
            |(_, _, var)| PhiArg::Var(var),
        ),
        map(parse_expr, |expr| PhiArg::Expr(expr)),
    ))(input)
}
