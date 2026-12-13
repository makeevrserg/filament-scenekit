use crate::expr::model::{Expr, ExprError};
use crate::value::model::Value;
use crate::value::util::is_loosely_equal;
use std::ops::Div as _;

fn check_arity(name: &str, count: usize, expected: usize) -> Result<(), ExprError> {
    if count == expected {
        Ok(())
    } else {
        Err(ExprError::WrongArity {
            name: name.to_string(),
            expected,
        })
    }
}

fn eval_unary_builtin(name: &str, args: &[f64]) -> Result<f64, ExprError> {
    check_arity(name, args.len(), 1)?;
    let value = args[0];
    match name {
        "floor" => Ok(value.floor()),
        "ceil" => Ok(value.ceil()),
        "round" => Ok(value.round()),
        "abs" => Ok(value.abs()),
        "sqrt" if value < 0.0 => Err(ExprError::NegativeSqrt),
        "sqrt" => Ok(value.sqrt()),
        "sin" => Ok(value.sin()),
        "cos" => Ok(value.cos()),
        "tan" => Ok(value.tan()),
        "sign" => Ok(value.signum()),
        "fract" => Ok(value - value.floor()),
        "exp" => Ok(value.exp()),
        "log" => Ok(value.ln()),
        _ => Err(ExprError::UnknownFunction {
            name: name.to_string(),
        }),
    }
}

fn eval_remap(args: &[f64]) -> Result<f64, ExprError> {
    check_arity("remap", args.len(), 5)?;
    let span = args[2] - args[1];
    let ratio = if span == 0.0 {
        f64::from(u8::from(args[0] >= args[1]))
    } else {
        let normalized = (args[0] - args[1]) / span;
        normalized.clamp(0.0, 1.0)
    };
    Ok(args[3] + ratio * (args[4] - args[3]))
}

fn eval_clamp(args: &[f64]) -> Result<f64, ExprError> {
    check_arity("clamp", args.len(), 3)?;
    if args[0] < args[1] {
        Ok(args[1])
    } else if args[0] > args[2] {
        Ok(args[2])
    } else {
        Ok(args[0])
    }
}

fn eval_smoothstep(args: &[f64]) -> Result<f64, ExprError> {
    check_arity("smoothstep", args.len(), 3)?;
    let normalized = (args[2] - args[0]) / (args[1] - args[0]);
    let clamped = normalized.clamp(0.0, 1.0);
    Ok(clamped * clamped * (3.0 - 2.0 * clamped))
}

fn eval_call(
    name: &str,
    args: &[Expr],
    vars: &dyn Fn(&str) -> Option<Value>,
) -> Result<Value, ExprError> {
    if name == "if" {
        let [condition, when_true, when_false] = args else {
            return Err(ExprError::WrongArity {
                name: name.to_string(),
                expected: 3,
            });
        };
        let branch = if eval_expr(condition, vars)?.is_truthy() {
            when_true
        } else {
            when_false
        };
        return eval_expr(branch, vars);
    }
    let numbers: Vec<f64> = args
        .iter()
        .map(|arg| eval_expr(arg, vars).map(|value| value.to_number()))
        .collect::<Result<_, _>>()?;
    let result = match name {
        "remap" => eval_remap(&numbers)?,
        "clamp" => eval_clamp(&numbers)?,
        "smoothstep" => eval_smoothstep(&numbers)?,
        "lerp" | "mix" => {
            check_arity(name, numbers.len(), 3)?;
            numbers[0] + (numbers[1] - numbers[0]) * numbers[2]
        }
        "pow" => {
            check_arity(name, numbers.len(), 2)?;
            numbers[0].powf(numbers[1])
        }
        "min" => {
            check_arity(name, numbers.len(), 2)?;
            numbers[0].min(numbers[1])
        }
        "max" => {
            check_arity(name, numbers.len(), 2)?;
            numbers[0].max(numbers[1])
        }
        "mod" => {
            check_arity(name, numbers.len(), 2)?;
            numbers[0] - numbers[1] * numbers[0].div(numbers[1]).floor()
        }
        "atan2" => {
            check_arity(name, numbers.len(), 2)?;
            numbers[0].atan2(numbers[1])
        }
        "step" => {
            check_arity(name, numbers.len(), 2)?;
            if numbers[1] >= numbers[0] { 1.0 } else { 0.0 }
        }
        _ => eval_unary_builtin(name, &numbers)?,
    };
    Ok(Value::Number(result))
}

pub(crate) fn eval_expr(
    expr: &Expr,
    vars: &dyn Fn(&str) -> Option<Value>,
) -> Result<Value, ExprError> {
    match expr {
        Expr::Literal(value) => Ok(value.clone()),
        Expr::Var(name) => {
            vars(name).ok_or_else(|| ExprError::UnknownIdentifier { name: name.clone() })
        }
        Expr::Unary { op, inner } => {
            let value = eval_expr(inner, vars)?;
            Ok(if *op == '!' {
                Value::Bool(!value.is_truthy())
            } else {
                Value::Number(-value.to_number())
            })
        }
        Expr::Binary { op, left, right } => {
            let lhs = eval_expr(left, vars)?;
            match *op {
                "&&" => {
                    return Ok(Value::Bool(
                        lhs.is_truthy() && eval_expr(right, vars)?.is_truthy(),
                    ));
                }
                "||" => {
                    return Ok(Value::Bool(
                        lhs.is_truthy() || eval_expr(right, vars)?.is_truthy(),
                    ));
                }
                _ => {}
            }
            let rhs = eval_expr(right, vars)?;
            let x = lhs.to_number();
            let y = rhs.to_number();
            Ok(match *op {
                "==" => Value::Bool(is_loosely_equal(&lhs, &rhs)),
                "!=" => Value::Bool(!is_loosely_equal(&lhs, &rhs)),
                "<" => Value::Bool(x < y),
                ">" => Value::Bool(x > y),
                "<=" => Value::Bool(x <= y),
                ">=" => Value::Bool(x >= y),
                "+" => Value::Number(x + y),
                "-" => Value::Number(x - y),
                "*" => Value::Number(x * y),
                "/" => Value::Number(x / y),
                _ => Value::Number(x - y * x.div(y).floor()),
            })
        }
        Expr::Call { name, args } => eval_call(name, args, vars),
    }
}
