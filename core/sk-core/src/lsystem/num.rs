use crate::expr::{self, Expr};
use crate::value::Value;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Builtin {
    Age,
    Born,
    Growth,
    Level,
    Index,
    Total,
    Length,
    Move,
    Scale,
    Rotate,
    X,
    Y,
    Z,
    Rnd,
}

pub(crate) const BUILTIN_COUNT: usize = 14;

impl Builtin {
    fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "_age" => Self::Age,
            "_born" => Self::Born,
            "_growth" => Self::Growth,
            "_level" => Self::Level,
            "_index" => Self::Index,
            "_total" => Self::Total,
            "_length" => Self::Length,
            "_move" => Self::Move,
            "_scale" => Self::Scale,
            "_rotate" => Self::Rotate,
            "_x" => Self::X,
            "_y" => Self::Y,
            "_z" => Self::Z,
            "_rnd" => Self::Rnd,
            _ => return None,
        })
    }

    fn dynamic(self) -> bool {
        matches!(self, Self::Age | Self::Growth | Self::X | Self::Y | Self::Z | Self::Length | Self::Index | Self::Total)
    }
}

#[derive(Debug, Clone, Copy)]
pub(crate) enum Op {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Eq,
    Ne,
    Lt,
    Gt,
    Le,
    Ge,
    And,
    Or,
}

#[derive(Debug, Clone, Copy)]
pub(crate) enum F1 {
    Floor,
    Ceil,
    Round,
    Abs,
    Sqrt,
    Sin,
    Cos,
    Tan,
    Sign,
    Fract,
    Exp,
    Log,
}

#[derive(Debug, Clone)]
pub(crate) enum Num {
    Const(f64),
    Builtin(Builtin),
    Param(u16),
    Arg(u16),
    Neg(Box<Num>),
    Not(Box<Num>),
    Bin(Op, Box<Num>, Box<Num>),
    If(Box<[Num; 3]>),
    Call1(F1, Box<Num>),
    Pow(Box<[Num; 2]>),
    Min(Box<[Num; 2]>),
    Max(Box<[Num; 2]>),
    Step(Box<[Num; 2]>),
    Atan2(Box<[Num; 2]>),
    Clamp(Box<[Num; 3]>),
    Lerp(Box<[Num; 3]>),
    Smoothstep(Box<[Num; 3]>),
    Remap(Box<[Num; 5]>),
    Random,
}

pub(crate) struct Env<'a> {
    pub builtins: &'a [f64; BUILTIN_COUNT],
    pub params: &'a [f64],
    pub args: &'a [f64],
}

#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Uses {
    pub dynamic: bool,
    pub params: bool,
    pub random: bool,
}

pub(crate) struct Scope<'a> {
    pub args: &'a [String],
    pub params: &'a [String],
}

impl Num {
    pub(crate) fn compile(source: &str, scope: &Scope) -> Result<(Num, Uses), String> {
        let expr = expr::parse(source)?;
        let mut uses = Uses::default();
        let num = lower(&expr, scope, &mut uses)?;
        Ok((num.fold(), uses))
    }

    pub(crate) fn eval(&self, env: &Env) -> f64 {
        match self {
            Num::Const(c) => *c,
            Num::Builtin(b) => env.builtins[*b as usize],
            Num::Param(i) => env.params.get(*i as usize).copied().unwrap_or(0.0),
            Num::Arg(i) => env.args.get(*i as usize).copied().unwrap_or(0.0),
            Num::Neg(a) => -a.eval(env),
            Num::Not(a) => truth(a.eval(env) == 0.0),
            Num::Bin(op, a, b) => {
                let x = a.eval(env);
                match op {
                    Op::And => return truth(x != 0.0 && b.eval(env) != 0.0),
                    Op::Or => return truth(x != 0.0 || b.eval(env) != 0.0),
                    _ => {}
                }
                let y = b.eval(env);
                match op {
                    Op::Add => x + y,
                    Op::Sub => x - y,
                    Op::Mul => x * y,
                    Op::Div => x / y,
                    Op::Mod => x - y * (x / y).floor(),
                    Op::Eq => truth(x == y),
                    Op::Ne => truth(x != y),
                    Op::Lt => truth(x < y),
                    Op::Gt => truth(x > y),
                    Op::Le => truth(x <= y),
                    Op::Ge => truth(x >= y),
                    Op::And | Op::Or => unreachable!(),
                }
            }
            Num::If(p) => {
                if p[0].eval(env) != 0.0 {
                    p[1].eval(env)
                } else {
                    p[2].eval(env)
                }
            }
            Num::Call1(f, a) => {
                let x = a.eval(env);
                match f {
                    F1::Floor => x.floor(),
                    F1::Ceil => x.ceil(),
                    F1::Round => x.round(),
                    F1::Abs => x.abs(),
                    F1::Sqrt => x.sqrt(),
                    F1::Sin => x.sin(),
                    F1::Cos => x.cos(),
                    F1::Tan => x.tan(),
                    F1::Sign => x.signum(),
                    F1::Fract => x - x.floor(),
                    F1::Exp => x.exp(),
                    F1::Log => x.ln(),
                }
            }
            Num::Pow(p) => p[0].eval(env).powf(p[1].eval(env)),
            Num::Min(p) => p[0].eval(env).min(p[1].eval(env)),
            Num::Max(p) => p[0].eval(env).max(p[1].eval(env)),
            Num::Step(p) => truth(p[1].eval(env) >= p[0].eval(env)),
            Num::Atan2(p) => p[0].eval(env).atan2(p[1].eval(env)),
            Num::Clamp(p) => {
                let (x, lo, hi) = (p[0].eval(env), p[1].eval(env), p[2].eval(env));
                if x < lo {
                    lo
                } else if x > hi {
                    hi
                } else {
                    x
                }
            }
            Num::Lerp(p) => {
                let a = p[0].eval(env);
                a + (p[1].eval(env) - a) * p[2].eval(env)
            }
            Num::Smoothstep(p) => {
                let (e0, e1, x) = (p[0].eval(env), p[1].eval(env), p[2].eval(env));
                let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
                t * t * (3.0 - 2.0 * t)
            }
            Num::Remap(p) => {
                let (x, a, b, c, d) = (p[0].eval(env), p[1].eval(env), p[2].eval(env), p[3].eval(env), p[4].eval(env));
                let span = b - a;
                let u = if span == 0.0 { truth(x >= a) } else { ((x - a) / span).clamp(0.0, 1.0) };
                c + u * (d - c)
            }
            Num::Random => env.builtins[Builtin::Rnd as usize],
        }
    }

    fn fold(self) -> Num {
        let empty = [0.0; BUILTIN_COUNT];
        if self.is_pure() {
            return Num::Const(self.eval(&Env { builtins: &empty, params: &[], args: &[] }));
        }
        self
    }

    fn is_pure(&self) -> bool {
        match self {
            Num::Const(_) => true,
            Num::Builtin(_) | Num::Param(_) | Num::Arg(_) | Num::Random => false,
            Num::Neg(a) | Num::Not(a) | Num::Call1(_, a) => a.is_pure(),
            Num::Bin(_, a, b) => a.is_pure() && b.is_pure(),
            Num::If(p) | Num::Clamp(p) | Num::Lerp(p) | Num::Smoothstep(p) => p.iter().all(Num::is_pure),
            Num::Pow(p) | Num::Min(p) | Num::Max(p) | Num::Step(p) | Num::Atan2(p) => p.iter().all(Num::is_pure),
            Num::Remap(p) => p.iter().all(Num::is_pure),
        }
    }
}

fn truth(b: bool) -> f64 {
    if b { 1.0 } else { 0.0 }
}

fn lower(expr: &Expr, scope: &Scope, uses: &mut Uses) -> Result<Num, String> {
    Ok(match expr {
        Expr::Literal(Value::Number(n)) => Num::Const(*n),
        Expr::Literal(Value::Bool(b)) => Num::Const(truth(*b)),
        Expr::Literal(other) => return Err(format!("{other:?} is not a number")),
        Expr::Var(name) => {
            if let Some(i) = scope.args.iter().position(|a| a == name) {
                Num::Arg(i as u16)
            } else if let Some(b) = Builtin::parse(name) {
                uses.dynamic |= b.dynamic();
                uses.random |= b == Builtin::Rnd;
                Num::Builtin(b)
            } else if let Some(i) = name.strip_prefix("params.").and_then(|p| scope.params.iter().position(|q| q == p)) {
                uses.params = true;
                Num::Param(i as u16)
            } else if name == "random" {
                uses.random = true;
                Num::Random
            } else if name.starts_with("params.") {
                Num::Const(0.0)
            } else {
                return Err(format!("unknown identifier {name}"));
            }
        }
        Expr::Unary(op, inner) => {
            let a = Box::new(lower(inner, scope, uses)?);
            if *op == '!' { Num::Not(a) } else { Num::Neg(a) }
        }
        Expr::Binary(op, a, b) => {
            let op = match *op {
                "+" => Op::Add,
                "-" => Op::Sub,
                "*" => Op::Mul,
                "/" => Op::Div,
                "%" => Op::Mod,
                "==" => Op::Eq,
                "!=" => Op::Ne,
                "<" => Op::Lt,
                ">" => Op::Gt,
                "<=" => Op::Le,
                ">=" => Op::Ge,
                "&&" => Op::And,
                "||" => Op::Or,
                other => return Err(format!("operator {other}")),
            };
            Num::Bin(op, Box::new(lower(a, scope, uses)?), Box::new(lower(b, scope, uses)?))
        }
        Expr::Call(name, args) => {
            let lowered: Vec<Num> = args.iter().map(|a| lower(a, scope, uses)).collect::<Result<_, _>>()?;
            call(name, lowered, uses)?
        }
    })
}

fn call(name: &str, args: Vec<Num>, uses: &mut Uses) -> Result<Num, String> {
    let n = args.len();
    let want = |k: usize| if n == k { Ok(()) } else { Err(format!("{name} takes {k} arguments")) };
    let two = |args: Vec<Num>| -> Box<[Num; 2]> {
        let mut it = args.into_iter();
        Box::new([it.next().unwrap_or(Num::Const(0.0)), it.next().unwrap_or(Num::Const(0.0))])
    };
    let three = |args: Vec<Num>| -> Box<[Num; 3]> {
        let mut it = args.into_iter();
        Box::new(std::array::from_fn(|_| it.next().unwrap_or(Num::Const(0.0))))
    };
    Ok(match name {
        "if" => {
            want(3)?;
            Num::If(three(args))
        }
        "clamp" => {
            want(3)?;
            Num::Clamp(three(args))
        }
        "lerp" | "mix" => {
            want(3)?;
            Num::Lerp(three(args))
        }
        "smoothstep" => {
            want(3)?;
            Num::Smoothstep(three(args))
        }
        "remap" => {
            want(5)?;
            let mut it = args.into_iter();
            Num::Remap(Box::new(std::array::from_fn(|_| it.next().unwrap_or(Num::Const(0.0)))))
        }
        "pow" => {
            want(2)?;
            Num::Pow(two(args))
        }
        "min" => {
            want(2)?;
            Num::Min(two(args))
        }
        "max" => {
            want(2)?;
            Num::Max(two(args))
        }
        "mod" => {
            want(2)?;
            let p = two(args);
            let [a, b] = *p;
            Num::Bin(Op::Mod, Box::new(a), Box::new(b))
        }
        "step" => {
            want(2)?;
            Num::Step(two(args))
        }
        "atan2" => {
            want(2)?;
            Num::Atan2(two(args))
        }
        "rand" | "random" => {
            uses.random = true;
            Num::Random
        }
        _ => {
            want(1)?;
            let f = match name {
                "floor" => F1::Floor,
                "ceil" => F1::Ceil,
                "round" => F1::Round,
                "abs" => F1::Abs,
                "sqrt" => F1::Sqrt,
                "sin" => F1::Sin,
                "cos" => F1::Cos,
                "tan" => F1::Tan,
                "sign" => F1::Sign,
                "fract" => F1::Fract,
                "exp" => F1::Exp,
                "log" => F1::Log,
                _ => return Err(format!("unknown function {name}")),
            };
            Num::Call1(f, Box::new(args.into_iter().next().unwrap_or(Num::Const(0.0))))
        }
    })
}
