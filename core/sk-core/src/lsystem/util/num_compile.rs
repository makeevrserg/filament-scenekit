use crate::expr::model::Expr;
use crate::expr::util::parse_expr;
use crate::lsystem::model::{
    BinaryOp, Builtin, CompileScope, CompiledNum, LSystemError, LogicOp, Num, UnaryFunc, Uses,
};
use crate::lsystem::util::{bool_to_f64, fold_num};
use crate::value::model::Value;

fn find_builtin(name: &str) -> Option<Builtin> {
    Some(match name {
        "_age" => Builtin::Age,
        "_born" => Builtin::Born,
        "_growth" => Builtin::Growth,
        "_level" => Builtin::Level,
        "_index" => Builtin::Index,
        "_total" => Builtin::Total,
        "_length" => Builtin::Length,
        "_move" => Builtin::Move,
        "_scale" => Builtin::Scale,
        "_rotate" => Builtin::Rotate,
        "_x" => Builtin::X,
        "_y" => Builtin::Y,
        "_z" => Builtin::Z,
        "_rnd" => Builtin::Rnd,
        _ => return None,
    })
}

fn is_dynamic_builtin(builtin: Builtin) -> bool {
    !matches!(builtin, Builtin::Level | Builtin::Rnd)
}

fn check_arity(name: &str, actual: usize, expected: usize) -> Result<(), LSystemError> {
    if actual == expected {
        Ok(())
    } else {
        Err(LSystemError::WrongArity {
            name: name.to_string(),
            expected,
        })
    }
}

fn take_two(args: Vec<Num>) -> Box<[Num; 2]> {
    let mut iter = args.into_iter();
    Box::new([
        iter.next().unwrap_or(Num::Const(0.0)),
        iter.next().unwrap_or(Num::Const(0.0)),
    ])
}

fn take_three(args: Vec<Num>) -> Box<[Num; 3]> {
    let mut iter = args.into_iter();
    Box::new(std::array::from_fn(|_| {
        iter.next().unwrap_or(Num::Const(0.0))
    }))
}

fn take_five(args: Vec<Num>) -> Box<[Num; 5]> {
    let mut iter = args.into_iter();
    Box::new(std::array::from_fn(|_| {
        iter.next().unwrap_or(Num::Const(0.0))
    }))
}

fn lower_unary_call(name: &str, args: Vec<Num>) -> Result<Num, LSystemError> {
    check_arity(name, args.len(), 1)?;
    let func = match name {
        "floor" => UnaryFunc::Floor,
        "ceil" => UnaryFunc::Ceil,
        "round" => UnaryFunc::Round,
        "abs" => UnaryFunc::Abs,
        "sqrt" => UnaryFunc::Sqrt,
        "sin" => UnaryFunc::Sin,
        "cos" => UnaryFunc::Cos,
        "tan" => UnaryFunc::Tan,
        "sign" => UnaryFunc::Sign,
        "fract" => UnaryFunc::Fract,
        "exp" => UnaryFunc::Exp,
        "log" => UnaryFunc::Log,
        _ => {
            return Err(LSystemError::UnknownFunction {
                name: name.to_string(),
            });
        }
    };
    let arg = args.into_iter().next().unwrap_or(Num::Const(0.0));
    Ok(Num::Call1 {
        func,
        arg: Box::new(arg),
    })
}

fn lower_binary_call(name: &str, args: Vec<Num>) -> Result<Num, LSystemError> {
    check_arity(name, args.len(), 2)?;
    match name {
        "pow" => Ok(Num::Pow(take_two(args))),
        "min" => Ok(Num::Min(take_two(args))),
        "max" => Ok(Num::Max(take_two(args))),
        "mod" => {
            let [left, right] = *take_two(args);
            Ok(Num::Bin {
                op: BinaryOp::Mod,
                left: Box::new(left),
                right: Box::new(right),
            })
        }
        "step" => Ok(Num::Step(take_two(args))),
        "atan2" => Ok(Num::Atan2(take_two(args))),
        _ => Err(LSystemError::UnknownFunction {
            name: name.to_string(),
        }),
    }
}

fn lower_call(name: &str, args: Vec<Num>, uses: &mut Uses) -> Result<Num, LSystemError> {
    let count = args.len();
    match name {
        "if" => {
            check_arity(name, count, 3)?;
            Ok(Num::If(take_three(args)))
        }
        "clamp" => {
            check_arity(name, count, 3)?;
            Ok(Num::Clamp(take_three(args)))
        }
        "lerp" | "mix" => {
            check_arity(name, count, 3)?;
            Ok(Num::Lerp(take_three(args)))
        }
        "smoothstep" => {
            check_arity(name, count, 3)?;
            Ok(Num::Smoothstep(take_three(args)))
        }
        "remap" => {
            check_arity(name, count, 5)?;
            Ok(Num::Remap(take_five(args)))
        }
        "pow" | "min" | "max" | "mod" | "step" | "atan2" => lower_binary_call(name, args),
        "rand" | "random" => {
            uses.random = true;
            Ok(Num::Random)
        }
        _ => lower_unary_call(name, args),
    }
}

fn lower_var(name: &str, scope: &CompileScope, uses: &mut Uses) -> Result<Num, LSystemError> {
    if let Some(index) = scope.args.iter().position(|arg| arg == name) {
        return Ok(Num::Arg(index as u16));
    }
    if let Some(builtin) = find_builtin(name) {
        uses.dynamic |= is_dynamic_builtin(builtin);
        uses.random |= builtin == Builtin::Rnd;
        return Ok(Num::Builtin(builtin));
    }
    if let Some(index) = name
        .strip_prefix("params.")
        .and_then(|param| scope.params.iter().position(|known| known == param))
    {
        uses.params = true;
        return Ok(Num::Param(index as u16));
    }
    if name == "random" {
        uses.random = true;
        return Ok(Num::Random);
    }
    if name.starts_with("params.") {
        return Ok(Num::Const(0.0));
    }
    Err(LSystemError::UnknownIdentifier {
        name: name.to_string(),
    })
}

fn lower_binary(op: &str, left: Num, right: Num) -> Result<Num, LSystemError> {
    let left_box = Box::new(left);
    let right_box = Box::new(right);
    match op {
        "&&" => Ok(Num::Logic {
            op: LogicOp::And,
            left: left_box,
            right: right_box,
        }),
        "||" => Ok(Num::Logic {
            op: LogicOp::Or,
            left: left_box,
            right: right_box,
        }),
        _ => {
            let binary_op = match op {
                "+" => BinaryOp::Add,
                "-" => BinaryOp::Sub,
                "*" => BinaryOp::Mul,
                "/" => BinaryOp::Div,
                "%" => BinaryOp::Mod,
                "==" => BinaryOp::Eq,
                "!=" => BinaryOp::Ne,
                "<" => BinaryOp::Lt,
                ">" => BinaryOp::Gt,
                "<=" => BinaryOp::Le,
                ">=" => BinaryOp::Ge,
                other => {
                    return Err(LSystemError::UnsupportedOperator {
                        operator: other.to_string(),
                    });
                }
            };
            Ok(Num::Bin {
                op: binary_op,
                left: left_box,
                right: right_box,
            })
        }
    }
}

fn lower_expr(expr: &Expr, scope: &CompileScope, uses: &mut Uses) -> Result<Num, LSystemError> {
    match expr {
        Expr::Literal(Value::Number(number)) => Ok(Num::Const(*number)),
        Expr::Literal(Value::Bool(flag)) => Ok(Num::Const(bool_to_f64(*flag))),
        Expr::Literal(other) => Err(LSystemError::NotANumber {
            value: format!("{other:?}"),
        }),
        Expr::Var(name) => lower_var(name, scope, uses),
        Expr::Unary { op, inner } => {
            let lowered = Box::new(lower_expr(inner, scope, uses)?);
            Ok(if *op == '!' {
                Num::Not(lowered)
            } else {
                Num::Neg(lowered)
            })
        }
        Expr::Binary { op, left, right } => {
            let lhs = lower_expr(left, scope, uses)?;
            let rhs = lower_expr(right, scope, uses)?;
            lower_binary(op, lhs, rhs)
        }
        Expr::Call { name, args } => {
            let lowered: Vec<Num> = args
                .iter()
                .map(|arg| lower_expr(arg, scope, uses))
                .collect::<Result<_, _>>()?;
            lower_call(name, lowered, uses)
        }
    }
}

pub(crate) fn compile_num(source: &str, scope: &CompileScope) -> Result<CompiledNum, LSystemError> {
    let expr = parse_expr(source)?;
    let mut uses = Uses {
        dynamic: false,
        params: false,
        random: false,
    };
    let num = lower_expr(&expr, scope, &mut uses)?;
    Ok(CompiledNum {
        num: fold_num(num),
        uses,
    })
}
