use super::derive::Derived;
use super::grammar::Grammar;
use super::num::{BUILTIN_COUNT, Builtin, Env};
use super::recipe::Values;
use crate::math::{Quat, Vec3, add, cross, mul, normalize};

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Command {
    Forward { draw: bool, half: bool },
    Offset { draw: bool },
    Turn(Vec3Axis, f64),
    TurnAround,
    RollAround,
    Push,
    Pop,
    MulStep,
    DivStep,
    MulWidth,
    MulAngle,
    Cut,
    Tropism,
    Level,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Vec3Axis {
    Heading,
    Left,
    Up,
}

pub(crate) fn command(symbol: char) -> Option<Command> {
    Some(match symbol {
        'F' => Command::Forward { draw: true, half: false },
        'H' => Command::Forward { draw: true, half: true },
        'f' => Command::Forward { draw: false, half: false },
        'h' => Command::Forward { draw: false, half: true },
        'M' => Command::Offset { draw: true },
        'm' => Command::Offset { draw: false },
        '+' => Command::Turn(Vec3Axis::Up, 1.0),
        '-' => Command::Turn(Vec3Axis::Up, -1.0),
        '&' => Command::Turn(Vec3Axis::Left, 1.0),
        '^' => Command::Turn(Vec3Axis::Left, -1.0),
        '\\' => Command::Turn(Vec3Axis::Heading, 1.0),
        '/' => Command::Turn(Vec3Axis::Heading, -1.0),
        '|' => Command::TurnAround,
        '*' => Command::RollAround,
        '[' => Command::Push,
        ']' => Command::Pop,
        '"' => Command::MulStep,
        '_' => Command::DivStep,
        '!' => Command::MulWidth,
        ';' => Command::MulAngle,
        '%' => Command::Cut,
        'T' => Command::Tropism,
        '$' => Command::Level,
        _ => return None,
    })
}

#[derive(Debug, Clone, Copy)]
pub struct Frame {
    pub symbol: char,
    pub position: Vec3,
    pub heading: Vec3,
    pub left: Vec3,
    pub up: Vec3,
    pub scale: Vec3,
    pub birth: u32,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct PathPoint {
    pub position: Vec3,
    pub heading: Vec3,
    pub up: Vec3,
    pub width: f32,
}

#[derive(Debug, Clone, Default)]
pub(crate) struct Path {
    pub pen: Option<char>,
    pub points: Vec<PathPoint>,
}

#[derive(Debug, Default)]
pub(crate) struct Drawing {
    pub frames: Vec<Frame>,
    pub paths: Vec<Path>,
}

#[derive(Debug, Clone, Copy)]
struct State {
    position: Vec3,
    heading: Vec3,
    left: Vec3,
    up: Vec3,
    width: f64,
    step: f64,
    angle: f64,
    path: usize,
    pen: Option<char>,
}

pub(crate) struct TurtleInput<'a> {
    pub grammar: &'a Grammar,
    pub derived: &'a Derived,
    pub values: &'a Values,
    pub growth: f64,
    pub params: &'a [f64],
    pub is_module: &'a dyn Fn(char) -> bool,
    pub is_pen: &'a dyn Fn(char) -> bool,
}

pub(crate) fn interpret(input: &TurtleInput) -> Drawing {
    let values = input.values;
    let mut out = Drawing::default();
    let mut state = State {
        position: [0.0; 3],
        heading: [0.0, 1.0, 0.0],
        left: [-1.0, 0.0, 0.0],
        up: [0.0, 0.0, 1.0],
        width: 1.0,
        step: values.step,
        angle: values.angle,
        path: usize::MAX,
        pen: None,
    };
    let mut stack: Vec<State> = Vec::new();
    let mut builtins = [0.0; BUILTIN_COUNT];
    builtins[Builtin::Growth as usize] = input.growth;
    builtins[Builtin::Move as usize] = values.step;
    builtins[Builtin::Rotate as usize] = values.angle;
    builtins[Builtin::Scale as usize] = values.scale;
    builtins[Builtin::Total as usize] = input.derived.items.len() as f64;
    let mut args_buf: Vec<f64> = Vec::new();
    let mut skip_depth: Option<usize> = None;
    for (index, item) in input.derived.items.iter().enumerate() {
        if let Some(depth) = skip_depth {
            match item.symbol {
                '[' => skip_depth = Some(depth + 1),
                ']' if depth == 0 => {
                    skip_depth = None;
                    if let Some(s) = stack.pop() {
                        state = s;
                    }
                }
                ']' => skip_depth = Some(depth - 1),
                _ => {}
            }
            continue;
        }
        let module = input.derived.module(input.grammar, item);
        let args: &[f64] = if module.lazy {
            builtins[Builtin::Age as usize] = input.growth - f64::from(item.born);
            builtins[Builtin::Born as usize] = f64::from(item.born);
            builtins[Builtin::Rnd as usize] = item.rnd;
            builtins[Builtin::Index as usize] = index as f64;
            builtins[Builtin::X as usize] = f64::from(state.position[0]);
            builtins[Builtin::Y as usize] = f64::from(state.position[1]);
            builtins[Builtin::Z as usize] = f64::from(state.position[2]);
            let context = input.derived.context(item);
            args_buf.clear();
            let env = Env { builtins: &builtins, params: input.params, args: context };
            args_buf.extend(module.args.iter().map(|a| a.num.eval(&env)));
            &args_buf
        } else {
            input.derived.args(item)
        };
        let arg = args.first().copied();
        if (input.is_module)(item.symbol) {
            let size = match args {
                [] => [state.width * values.scale; 3],
                [s] => [*s; 3],
                [x, y, z, ..] => [*x, *y, *z],
                [x, y] => [*x, *y, 1.0],
            };
            out.frames.push(Frame {
                symbol: item.symbol,
                position: state.position,
                heading: state.heading,
                left: state.left,
                up: state.up,
                scale: size.map(|v| v as f32),
                birth: item.born,
            });
            continue;
        }
        if (input.is_pen)(item.symbol) {
            state.pen = Some(item.symbol);
            state.path = usize::MAX;
            continue;
        }
        let Some(cmd) = command(item.symbol) else { continue };
        match cmd {
            Command::Forward { draw, half } => {
                let mut length = arg.unwrap_or(state.step);
                if half {
                    length *= 0.5;
                }
                if draw {
                    ensure_path(&mut out, &mut state);
                }
                state.position = add(state.position, mul(state.heading, length as f32));
                if draw {
                    push_point(&mut out, &state);
                } else {
                    state.path = usize::MAX;
                }
            }
            Command::Offset { draw } => {
                let o = [args.first().copied().unwrap_or(0.0), args.get(1).copied().unwrap_or(0.0), args.get(2).copied().unwrap_or(0.0)];
                if draw {
                    ensure_path(&mut out, &mut state);
                }
                let d = add(add(mul(state.left, o[0] as f32), mul(state.heading, o[1] as f32)), mul(state.up, o[2] as f32));
                state.position = add(state.position, d);
                if draw {
                    push_point(&mut out, &state);
                } else {
                    state.path = usize::MAX;
                }
            }
            Command::Turn(axis, sign) => {
                let degrees = arg.unwrap_or(state.angle) * sign;
                rotate(&mut state, axis, degrees);
            }
            Command::TurnAround => rotate(&mut state, Vec3Axis::Up, 180.0),
            Command::RollAround => rotate(&mut state, Vec3Axis::Heading, 180.0),
            Command::Push => {
                stack.push(state);
                state.path = usize::MAX;
            }
            Command::Pop => {
                if let Some(s) = stack.pop() {
                    state = s;
                    state.path = usize::MAX;
                }
            }
            Command::MulStep => state.step *= arg.unwrap_or(values.move_multiplier),
            Command::DivStep => state.step /= arg.unwrap_or(values.move_multiplier),
            Command::MulWidth => state.width *= arg.unwrap_or(values.scale_multiplier),
            Command::MulAngle => state.angle *= arg.unwrap_or(values.angle_multiplier),
            Command::Cut => skip_depth = Some(0),
            Command::Tropism => {
                let t = arg.unwrap_or(values.tropism) as f32;
                let bent = add(state.heading, mul([0.0, -1.0, 0.0], t));
                if let Some(h) = normalize(bent) {
                    let q = Quat::from_to(state.heading, h);
                    state.heading = h;
                    state.left = q.rotate(state.left);
                    state.up = q.rotate(state.up);
                }
            }
            Command::Level => {
                if let Some(l) = normalize(cross([0.0, 1.0, 0.0], state.heading)) {
                    state.left = l;
                    state.up = cross(state.heading, l);
                }
            }
        }
    }
    out
}

fn rotate(state: &mut State, axis: Vec3Axis, degrees: f64) {
    let a = match axis {
        Vec3Axis::Heading => state.heading,
        Vec3Axis::Left => state.left,
        Vec3Axis::Up => state.up,
    };
    let q = Quat::from_axis_angle(a, (degrees as f32).to_radians());
    state.heading = q.rotate(state.heading);
    state.left = q.rotate(state.left);
    state.up = q.rotate(state.up);
}

fn ensure_path(out: &mut Drawing, state: &mut State) {
    if state.path != usize::MAX {
        return;
    }
    state.path = out.paths.len();
    out.paths.push(Path { pen: state.pen, points: Vec::new() });
    out.paths[state.path].points.push(PathPoint { position: state.position, heading: state.heading, up: state.up, width: state.width as f32 });
}

fn push_point(out: &mut Drawing, state: &State) {
    out.paths[state.path].points.push(PathPoint { position: state.position, heading: state.heading, up: state.up, width: state.width as f32 });
}
