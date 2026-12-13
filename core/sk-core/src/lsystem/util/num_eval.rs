use crate::lsystem::model::{BinaryOp, Builtin, EvalEnv, LogicOp, Num, UnaryFunc};
use std::ops::Div as _;

pub(crate) fn bool_to_f64(flag: bool) -> f64 {
    if flag { 1.0 } else { 0.0 }
}

fn eval_binary(op: BinaryOp, left: f64, right: f64) -> f64 {
    match op {
        BinaryOp::Add => left + right,
        BinaryOp::Sub => left - right,
        BinaryOp::Mul => left * right,
        BinaryOp::Div => left / right,
        BinaryOp::Mod => left - right * left.div(right).floor(),
        BinaryOp::Eq => bool_to_f64(left == right),
        BinaryOp::Ne => bool_to_f64(left != right),
        BinaryOp::Lt => bool_to_f64(left < right),
        BinaryOp::Gt => bool_to_f64(left > right),
        BinaryOp::Le => bool_to_f64(left <= right),
        BinaryOp::Ge => bool_to_f64(left >= right),
    }
}

fn eval_unary(func: UnaryFunc, value: f64) -> f64 {
    match func {
        UnaryFunc::Floor => value.floor(),
        UnaryFunc::Ceil => value.ceil(),
        UnaryFunc::Round => value.round(),
        UnaryFunc::Abs => value.abs(),
        UnaryFunc::Sqrt => value.sqrt(),
        UnaryFunc::Sin => value.sin(),
        UnaryFunc::Cos => value.cos(),
        UnaryFunc::Tan => value.tan(),
        UnaryFunc::Sign => value.signum(),
        UnaryFunc::Fract => value - value.floor(),
        UnaryFunc::Exp => value.exp(),
        UnaryFunc::Log => value.ln(),
    }
}

fn eval_clamp(args: &[Num; 3], env: &EvalEnv) -> f64 {
    let value = eval_num(&args[0], env);
    let low = eval_num(&args[1], env);
    let high = eval_num(&args[2], env);
    if value < low {
        low
    } else if value > high {
        high
    } else {
        value
    }
}

fn eval_smoothstep(args: &[Num; 3], env: &EvalEnv) -> f64 {
    let edge0 = eval_num(&args[0], env);
    let edge1 = eval_num(&args[1], env);
    let value = eval_num(&args[2], env);
    let normalized = (value - edge0) / (edge1 - edge0);
    let clamped = normalized.clamp(0.0, 1.0);
    clamped * clamped * (3.0 - 2.0 * clamped)
}

fn eval_remap(args: &[Num; 5], env: &EvalEnv) -> f64 {
    let value = eval_num(&args[0], env);
    let in_min = eval_num(&args[1], env);
    let in_max = eval_num(&args[2], env);
    let out_min = eval_num(&args[3], env);
    let out_max = eval_num(&args[4], env);
    let span = in_max - in_min;
    let ratio = if span == 0.0 {
        bool_to_f64(value >= in_min)
    } else {
        let normalized = (value - in_min) / span;
        normalized.clamp(0.0, 1.0)
    };
    out_min + ratio * (out_max - out_min)
}

pub(crate) fn is_pure_num(num: &Num) -> bool {
    match num {
        Num::Const(_) => true,
        Num::Builtin(_) | Num::Param(_) | Num::Arg(_) | Num::Random => false,
        Num::Neg(inner) | Num::Not(inner) | Num::Call1 { arg: inner, .. } => is_pure_num(inner),
        Num::Bin { left, right, .. } | Num::Logic { left, right, .. } => {
            is_pure_num(left) && is_pure_num(right)
        }
        Num::If(args) | Num::Clamp(args) | Num::Lerp(args) | Num::Smoothstep(args) => {
            args.iter().all(is_pure_num)
        }
        Num::Pow(args) | Num::Min(args) | Num::Max(args) | Num::Step(args) | Num::Atan2(args) => {
            args.iter().all(is_pure_num)
        }
        Num::Remap(args) => args.iter().all(is_pure_num),
    }
}

pub(crate) fn eval_num(num: &Num, env: &EvalEnv) -> f64 {
    match num {
        Num::Const(value) => *value,
        Num::Builtin(builtin) => env.builtins[*builtin as usize],
        Num::Param(index) => env.params.get(*index as usize).copied().unwrap_or(0.0),
        Num::Arg(index) => env.args.get(*index as usize).copied().unwrap_or(0.0),
        Num::Neg(inner) => -eval_num(inner, env),
        Num::Not(inner) => bool_to_f64(eval_num(inner, env) == 0.0),
        Num::Bin { op, left, right } => eval_binary(*op, eval_num(left, env), eval_num(right, env)),
        Num::Logic { op, left, right } => {
            let lhs = eval_num(left, env) != 0.0;
            match op {
                LogicOp::And => bool_to_f64(lhs && eval_num(right, env) != 0.0),
                LogicOp::Or => bool_to_f64(lhs || eval_num(right, env) != 0.0),
            }
        }
        Num::If(args) => {
            if eval_num(&args[0], env) != 0.0 {
                eval_num(&args[1], env)
            } else {
                eval_num(&args[2], env)
            }
        }
        Num::Call1 { func, arg } => eval_unary(*func, eval_num(arg, env)),
        Num::Pow(args) => eval_num(&args[0], env).powf(eval_num(&args[1], env)),
        Num::Min(args) => eval_num(&args[0], env).min(eval_num(&args[1], env)),
        Num::Max(args) => eval_num(&args[0], env).max(eval_num(&args[1], env)),
        Num::Step(args) => bool_to_f64(eval_num(&args[1], env) >= eval_num(&args[0], env)),
        Num::Atan2(args) => eval_num(&args[0], env).atan2(eval_num(&args[1], env)),
        Num::Clamp(args) => eval_clamp(args, env),
        Num::Lerp(args) => {
            let start = eval_num(&args[0], env);
            start + (eval_num(&args[1], env) - start) * eval_num(&args[2], env)
        }
        Num::Smoothstep(args) => eval_smoothstep(args, env),
        Num::Remap(args) => eval_remap(args, env),
        Num::Random => env.builtins[Builtin::Rnd as usize],
    }
}

pub(crate) fn fold_num(num: Num) -> Num {
    if !is_pure_num(&num) {
        return num;
    }
    let empty = [0.0; Builtin::COUNT];
    Num::Const(eval_num(
        &num,
        &EvalEnv {
            builtins: &empty,
            params: &[],
            args: &[],
        },
    ))
}
