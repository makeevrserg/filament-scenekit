use super::derive::Derived;
use super::grammar::Grammar;
use super::num::{BUILTIN_COUNT, Builtin, Env};
use super::recipe::Values;
use crate::math::{Quat, Vec3, add, cross, dot, length, mul, normalize, sub};

#[derive(Debug, Clone, Copy, PartialEq)]
enum Command {
    Forward { draw: bool, scale: f64 },
    Offset { draw: bool },
    MoveTo { draw: bool },
    Return,
    Turn(Axis, f64),
    TurnAround,
    RollAround,
    Push,
    Pop,
    Step { divide: bool },
    Width { divide: bool },
    Angle,
    Cut,
    Tropism,
    Level,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Axis {
    Heading,
    Left,
    Up,
}

fn command(symbol: char) -> Option<Command> {
    Some(match symbol {
        'F' | 'G' => Command::Forward { draw: true, scale: 1.0 },
        'H' => Command::Forward { draw: true, scale: 0.5 },
        'f' => Command::Forward { draw: false, scale: 1.0 },
        'h' => Command::Forward { draw: false, scale: 0.5 },
        'M' => Command::Offset { draw: true },
        'm' => Command::Offset { draw: false },
        'P' => Command::MoveTo { draw: true },
        'p' => Command::MoveTo { draw: false },
        'R' | 'r' => Command::Return,
        '+' => Command::Turn(Axis::Up, 1.0),
        '-' => Command::Turn(Axis::Up, -1.0),
        '&' => Command::Turn(Axis::Left, 1.0),
        '^' => Command::Turn(Axis::Left, -1.0),
        '\\' => Command::Turn(Axis::Heading, 1.0),
        '/' => Command::Turn(Axis::Heading, -1.0),
        '|' => Command::TurnAround,
        '*' => Command::RollAround,
        '[' => Command::Push,
        ']' => Command::Pop,
        '"' => Command::Step { divide: false },
        '_' => Command::Step { divide: true },
        '!' => Command::Width { divide: false },
        '?' => Command::Width { divide: true },
        ';' => Command::Angle,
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
    pub up: Vec3,
    pub width: f32,
    pub distance: f32,
}

#[derive(Debug, Clone, Default)]
pub(crate) struct Path {
    pub pen: Option<char>,
    pub root: f32,
    pub points: Vec<PathPoint>,
}

#[derive(Debug, Default)]
pub(crate) struct Drawing {
    pub frames: Vec<Frame>,
    pub paths: Vec<Path>,
    pub length: f32,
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
    distance: f64,
    path: usize,
    pen: Option<char>,
    pen_root: f64,
    origin: usize,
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

pub(crate) fn birth_progress(growth: f64, level: u32) -> f64 {
    if level == 0 { 1.0 } else { (growth - f64::from(level) + 1.0).clamp(0.0, 1.0) }
}

const NO_PATH: usize = usize::MAX;

pub(crate) fn interpret(input: &TurtleInput, out: &mut Drawing) {
    let values = input.values;
    out.frames.clear();
    out.paths.clear();
    out.length = 0.0;
    let initial = State {
        position: [0.0; 3],
        heading: [0.0, 1.0, 0.0],
        left: [-1.0, 0.0, 0.0],
        up: [0.0, 0.0, 1.0],
        width: 1.0,
        step: values.step,
        angle: values.angle,
        distance: 0.0,
        path: NO_PATH,
        pen: None,
        pen_root: 0.0,
        origin: 0,
    };
    let mut state = initial;
    let mut stack: Vec<State> = Vec::new();
    let mut builtins = [0.0; BUILTIN_COUNT];
    builtins[Builtin::Growth as usize] = input.growth;
    builtins[Builtin::Move as usize] = values.step;
    builtins[Builtin::Rotate as usize] = values.angle;
    builtins[Builtin::Scale as usize] = values.scale;
    builtins[Builtin::Total as usize] = input.derived.items.len() as f64;
    let mut args_buf: Vec<f64> = Vec::new();
    let mut skip: Option<usize> = None;
    for (index, item) in input.derived.items.iter().enumerate() {
        if let Some(depth) = skip {
            match item.symbol {
                '[' => skip = Some(depth + 1),
                ']' if depth == 0 => {
                    skip = None;
                    if let Some(s) = stack.pop() {
                        state = s;
                    }
                }
                ']' => skip = Some(depth - 1),
                _ => {}
            }
            continue;
        }
        let module = input.derived.module(input.grammar, item);
        let born = birth_progress(input.growth, item.level);
        let args: &[f64] = if module.lazy {
            builtins[Builtin::Age as usize] = (input.growth - f64::from(item.level)).max(0.0);
            builtins[Builtin::Born as usize] = born;
            builtins[Builtin::Level as usize] = f64::from(item.level);
            builtins[Builtin::Rnd as usize] = item.rnd;
            builtins[Builtin::Index as usize] = index as f64;
            builtins[Builtin::Length as usize] = state.distance;
            builtins[Builtin::X as usize] = f64::from(state.position[0]);
            builtins[Builtin::Y as usize] = f64::from(state.position[1]);
            builtins[Builtin::Z as usize] = f64::from(state.position[2]);
            args_buf.clear();
            let env = Env { builtins: &builtins, params: input.params, args: input.derived.context(item) };
            args_buf.extend(module.args.iter().map(|a| a.num.eval(&env)));
            &args_buf
        } else {
            input.derived.args(item)
        };
        let arg = args.first().copied();
        if (input.is_module)(item.symbol) {
            let grow = if values.grow_scale { born } else { 1.0 };
            let size = match args {
                [s] => [*s; 3],
                [x, y, z, ..] => [*x, *y, *z],
                _ => [state.width; 3],
            };
            out.frames.push(Frame {
                symbol: item.symbol,
                position: state.position,
                heading: state.heading,
                left: state.left,
                up: state.up,
                scale: size.map(|v| (v * grow) as f32),
                birth: item.level,
            });
            continue;
        }
        if (input.is_pen)(item.symbol) {
            state.pen = Some(item.symbol);
            state.pen_root = state.distance;
            state.path = NO_PATH;
            continue;
        }
        let Some(cmd) = command(item.symbol) else { continue };
        match cmd {
            Command::Forward { draw, scale } => {
                let mut length = arg.unwrap_or(state.step) * scale;
                if values.grow_move {
                    length *= born;
                }
                let target = add(state.position, mul(state.heading, length as f32));
                travel(out, &mut state, target, draw);
            }
            Command::Offset { draw } => {
                let o = [arg.unwrap_or(0.0), args.get(1).copied().unwrap_or(0.0), args.get(2).copied().unwrap_or(0.0)];
                let d = add(add(mul(state.left, o[0] as f32), mul(state.heading, o[1] as f32)), mul(state.up, o[2] as f32));
                let target = add(state.position, d);
                travel(out, &mut state, target, draw);
            }
            Command::MoveTo { draw } => {
                let target = [arg.unwrap_or(0.0), args.get(1).copied().unwrap_or(0.0), args.get(2).copied().unwrap_or(0.0)].map(|v| v as f32);
                travel(out, &mut state, target, draw);
            }
            Command::Return => {
                let origin = if state.origin == 0 { initial } else { stack.get(state.origin - 1).copied().unwrap_or(initial) };
                state.position = origin.position;
                state.heading = origin.heading;
                state.left = origin.left;
                state.up = origin.up;
                state.path = NO_PATH;
            }
            Command::Turn(axis, sign) => {
                let mut degrees = arg.unwrap_or(state.angle) * sign;
                if values.grow_angle {
                    degrees *= born;
                }
                rotate(&mut state, axis, degrees);
            }
            Command::TurnAround => rotate(&mut state, Axis::Up, 180.0),
            Command::RollAround => rotate(&mut state, Axis::Heading, 180.0),
            Command::Push => {
                stack.push(state);
                state.origin = stack.len();
                state.path = NO_PATH;
            }
            Command::Pop => {
                if let Some(s) = stack.pop() {
                    state = s;
                }
            }
            Command::Step { divide } => {
                let k = arg.unwrap_or(values.move_multiplier);
                if divide { state.step /= k } else { state.step *= k }
            }
            Command::Width { divide } => {
                let mut k = arg.unwrap_or(values.scale_multiplier);
                if values.grow_scale {
                    k = k.powf(born);
                }
                if divide { state.width /= k } else { state.width *= k }
            }
            Command::Angle => state.angle *= arg.unwrap_or(values.angle_multiplier),
            Command::Cut => skip = Some(0),
            Command::Tropism => {
                let mut t = values.tropism * arg.unwrap_or(1.0);
                if values.grow_angle {
                    t *= born;
                }
                if let Some(h) = normalize(add(state.heading, [0.0, -(t as f32), 0.0])) {
                    if let Some(u) = normalize(sub(state.up, mul(h, dot(state.up, h)))) {
                        state.up = u;
                        state.left = cross(u, h);
                    }
                    state.heading = h;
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
}

fn travel(out: &mut Drawing, state: &mut State, target: Vec3, draw: bool) {
    let step = length(sub(target, state.position));
    if draw && state.path == NO_PATH {
        state.path = out.paths.len();
        out.paths.push(Path {
            pen: state.pen,
            root: if state.pen.is_some() { state.pen_root as f32 } else { state.distance as f32 },
            points: vec![PathPoint { position: state.position, up: state.up, width: state.width as f32, distance: state.distance as f32 }],
        });
    }
    state.position = target;
    state.distance += f64::from(step);
    if draw {
        out.paths[state.path].points.push(PathPoint { position: target, up: state.up, width: state.width as f32, distance: state.distance as f32 });
    } else {
        state.path = NO_PATH;
    }
    out.length = out.length.max(state.distance as f32);
}

fn rotate(state: &mut State, axis: Axis, degrees: f64) {
    let a = match axis {
        Axis::Heading => state.heading,
        Axis::Left => state.left,
        Axis::Up => state.up,
    };
    let q = Quat::from_axis_angle(a, (degrees as f32).to_radians());
    state.heading = q.rotate(state.heading);
    state.left = q.rotate(state.left);
    state.up = q.rotate(state.up);
}
