use crate::lsystem::model::Builtin;

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Num {
    Const(f64),
    Builtin(Builtin),
    Param(u16),
    Arg(u16),
    Neg(Box<Num>),
    Not(Box<Num>),
    Bin {
        op: BinaryOp,
        left: Box<Num>,
        right: Box<Num>,
    },
    Logic {
        op: LogicOp,
        left: Box<Num>,
        right: Box<Num>,
    },
    If(Box<[Num; 3]>),
    Call1 {
        func: UnaryFunc,
        arg: Box<Num>,
    },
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BinaryOp {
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
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LogicOp {
    And,
    Or,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum UnaryFunc {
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
