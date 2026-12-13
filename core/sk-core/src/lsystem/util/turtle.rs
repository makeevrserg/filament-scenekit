use crate::lsystem::model::{
    Branch, Builtin, Drawing, EvalEnv, Frame, Item, Path, PathPoint, Routes, TurnAxis,
    TurtleCommand, TurtleInput, TurtleState, Values,
};
use crate::lsystem::util::{eval_num, read_item_args, read_item_context, select_item_module};
use crate::math::model::Vec3;
use crate::math::util::{
    add, build_quat_from_axis_angle, compute_length, cross, dot, mul, normalize, sub,
};

const NO_PATH: usize = usize::MAX;

pub(crate) fn birth_progress(growth: f64, level: u32) -> f64 {
    if level == 0 {
        return 1.0;
    }
    let progress = growth - f64::from(level) + 1.0;
    progress.clamp(0.0, 1.0)
}

pub(crate) fn build_empty_drawing() -> Drawing {
    Drawing {
        frames: Vec::new(),
        paths: Vec::new(),
        length: 0.0,
        branches: Vec::new(),
        routes: Routes {
            low: Vec::new(),
            first: Vec::new(),
            high: Vec::new(),
            weight: Vec::new(),
            sum: Vec::new(),
            last: Vec::new(),
            run: Vec::new(),
        },
    }
}

pub(crate) fn read_drawing_route(drawing: &Drawing, node: u32, stage: u32) -> [f32; 2] {
    let index = node as usize;
    match (
        drawing.routes.low.get(index),
        drawing.routes.first.get(index),
    ) {
        (Some(&low), Some(&first)) => [low, drawing.routes.high[(first + stage) as usize]],
        _ => [0.0, 1.0],
    }
}

fn contains_ascii_symbol(flags: &[bool; 128], symbol: char) -> bool {
    symbol.is_ascii() && flags[symbol as usize]
}

fn find_command(symbol: char) -> Option<TurtleCommand> {
    Some(match symbol {
        'F' | 'G' => TurtleCommand::Forward {
            draw: true,
            scale: 1.0,
        },
        'H' => TurtleCommand::Forward {
            draw: true,
            scale: 0.5,
        },
        'f' => TurtleCommand::Forward {
            draw: false,
            scale: 1.0,
        },
        'h' => TurtleCommand::Forward {
            draw: false,
            scale: 0.5,
        },
        'M' => TurtleCommand::Offset { draw: true },
        'm' => TurtleCommand::Offset { draw: false },
        'P' => TurtleCommand::MoveTo { draw: true },
        'p' => TurtleCommand::MoveTo { draw: false },
        'R' | 'r' => TurtleCommand::Return,
        '+' => TurtleCommand::Turn {
            axis: TurnAxis::Up,
            sign: 1.0,
        },
        '-' => TurtleCommand::Turn {
            axis: TurnAxis::Up,
            sign: -1.0,
        },
        '&' => TurtleCommand::Turn {
            axis: TurnAxis::Left,
            sign: 1.0,
        },
        '^' => TurtleCommand::Turn {
            axis: TurnAxis::Left,
            sign: -1.0,
        },
        '\\' => TurtleCommand::Turn {
            axis: TurnAxis::Heading,
            sign: 1.0,
        },
        '/' => TurtleCommand::Turn {
            axis: TurnAxis::Heading,
            sign: -1.0,
        },
        '|' => TurtleCommand::TurnAround,
        '*' => TurtleCommand::RollAround,
        '[' => TurtleCommand::Push,
        ']' => TurtleCommand::Pop,
        '"' => TurtleCommand::Step { divide: false },
        '_' => TurtleCommand::Step { divide: true },
        '!' => TurtleCommand::Width { divide: false },
        '?' => TurtleCommand::Width { divide: true },
        ';' => TurtleCommand::Angle,
        '%' => TurtleCommand::Cut,
        'T' => TurtleCommand::Tropism,
        '$' => TurtleCommand::Level,
        _ => return None,
    })
}

fn rotate_state(state: &mut TurtleState, axis: TurnAxis, degrees: f64) {
    let vector = match axis {
        TurnAxis::Heading => state.heading,
        TurnAxis::Left => state.left,
        TurnAxis::Up => state.up,
    };
    let quat = build_quat_from_axis_angle(vector, (degrees as f32).to_radians());
    state.heading = quat.rotate(state.heading);
    state.left = quat.rotate(state.left);
    state.up = quat.rotate(state.up);
}

fn travel(out: &mut Drawing, state: &mut TurtleState, target: Vec3, draw: bool) {
    let step = compute_length(sub(target, state.position));
    let node = state.node;
    let stage = out.branches[node as usize].spawned;
    if draw && state.path == NO_PATH {
        state.path = out.paths.len();
        out.paths.push(Path {
            pen: state.pen,
            root: if state.pen.is_some() {
                state.pen_root as f32
            } else {
                state.distance as f32
            },
            points: vec![PathPoint {
                position: state.position,
                up: state.up,
                width: state.width as f32,
                distance: state.distance as f32,
                node,
                stage,
            }],
        });
    }
    state.position = target;
    state.distance += f64::from(step);
    if draw {
        let branch = &mut out.branches[node as usize];
        branch.drawn = branch.drawn.max(stage as i32);
        out.paths[state.path].points.push(PathPoint {
            position: target,
            up: state.up,
            width: state.width as f32,
            distance: state.distance as f32,
            node,
            stage,
        });
    } else {
        state.path = NO_PATH;
    }
    out.length = out.length.max(state.distance as f32);
}

fn assign_routes(out: &mut Drawing) {
    let count = out.branches.len();
    let routes = &mut out.routes;
    routes.weight.clear();
    routes.weight.resize(count, 0);
    routes.sum.clear();
    routes.sum.resize(count, 0);
    routes.last.clear();
    routes.last.resize(count, -1);
    for index in (0..count).rev() {
        let branch = out.branches[index];
        let tail = u32::from(branch.drawn > routes.last[index]);
        let weight = routes.sum[index] + tail;
        routes.weight[index] = weight;
        if index > 0 && weight > 0 {
            let parent = branch.parent as usize;
            routes.sum[parent] += weight;
            routes.last[parent] = routes.last[parent].max(branch.at as i32);
        }
    }
    routes.first.clear();
    let mut total = 0_u32;
    for branch in &out.branches {
        routes.first.push(total);
        total += branch.spawned + 1;
    }
    routes.high.clear();
    routes.high.resize(total as usize, 1.0);
    routes.low.clear();
    routes.low.resize(count, 0.0);
    routes.run.clear();
    routes.run.resize(count, 1.0);
    for index in 0..count {
        if index == 0 {
            routes.run[0] = 1.0;
            continue;
        }
        let branch = out.branches[index];
        let parent = branch.parent as usize;
        let weight = routes.weight[index];
        let span = routes.high[routes.first[parent] as usize] - routes.low[parent];
        let share = if weight > 0 && routes.weight[parent] > 0 {
            span * weight as f32 / routes.weight[parent] as f32
        } else {
            0.0
        };
        let top = routes.run[parent];
        routes.low[index] = top - share;
        routes.high[routes.first[index] as usize] = top;
        routes.run[index] = top;
        routes.run[parent] = top - share;
        let slot = (routes.first[parent] + branch.at + 1) as usize;
        routes.high[slot] = routes.run[parent];
    }
}

fn advance_skip(
    symbol: char,
    depth: usize,
    stack: &mut Vec<TurtleState>,
    state: &mut TurtleState,
) -> Option<usize> {
    match symbol {
        '[' => Some(depth + 1),
        ']' if depth == 0 => {
            if let Some(restored) = stack.pop() {
                *state = restored;
            }
            None
        }
        ']' => Some(depth - 1),
        _ => Some(depth),
    }
}

fn resolve_item_args<'a>(
    input: &'a TurtleInput,
    item: &Item,
    index: usize,
    born: f64,
    state: &TurtleState,
    builtins: &mut [f64; Builtin::COUNT],
    args_buf: &'a mut Vec<f64>,
) -> &'a [f64] {
    let module = select_item_module(input.grammar, item);
    if !module.lazy {
        return read_item_args(input.derived, item);
    }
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
    let env = EvalEnv {
        builtins,
        params: input.params,
        args: read_item_context(input.derived, item),
    };
    args_buf.extend(module.args.iter().map(|arg| eval_num(&arg.num, &env)));
    args_buf.as_slice()
}

fn record_module_frame(
    out: &mut Drawing,
    state: &TurtleState,
    item: &Item,
    args: &[f64],
    born: f64,
    grow_scale: bool,
) {
    let grow = if grow_scale { born } else { 1.0 };
    let size = match args {
        [uniform] => [*uniform; 3],
        [x, y, z, ..] => [*x, *y, *z],
        _ => [state.width; 3],
    };
    out.frames.push(Frame {
        symbol: item.symbol,
        position: state.position,
        heading: state.heading,
        left: state.left,
        up: state.up,
        scale: size.map(|component| (component * grow) as f32),
        birth: item.level,
    });
}

fn apply_tropism(state: &mut TurtleState, strength: f64) {
    let Some(heading) = normalize(add(state.heading, [0.0, -(strength as f32), 0.0])) else {
        return;
    };
    if let Some(up) = normalize(sub(state.up, mul(heading, dot(state.up, heading)))) {
        state.up = up;
        state.left = cross(up, heading);
    }
    state.heading = heading;
}

fn apply_move_command(
    cmd: TurtleCommand,
    args: &[f64],
    born: f64,
    grow_move: bool,
    state: &mut TurtleState,
    out: &mut Drawing,
) {
    let first_arg = args.first().copied();
    match cmd {
        TurtleCommand::Forward { draw, scale } => {
            let base_length = first_arg.unwrap_or(state.step) * scale;
            let length = if grow_move {
                base_length * born
            } else {
                base_length
            };
            let target = add(state.position, mul(state.heading, length as f32));
            travel(out, state, target, draw);
        }
        TurtleCommand::Offset { draw } => {
            let offset = [
                first_arg.unwrap_or(0.0),
                args.get(1).copied().unwrap_or(0.0),
                args.get(2).copied().unwrap_or(0.0),
            ];
            let delta = add(
                add(
                    mul(state.left, offset[0] as f32),
                    mul(state.heading, offset[1] as f32),
                ),
                mul(state.up, offset[2] as f32),
            );
            travel(out, state, add(state.position, delta), draw);
        }
        TurtleCommand::MoveTo { draw } => {
            let target = [
                first_arg.unwrap_or(0.0),
                args.get(1).copied().unwrap_or(0.0),
                args.get(2).copied().unwrap_or(0.0),
            ]
            .map(|val| val as f32);
            travel(out, state, target, draw);
        }
        _ => {}
    }
}

fn apply_orientation_command(
    cmd: TurtleCommand,
    first_arg: Option<f64>,
    born: f64,
    values: &Values,
    state: &mut TurtleState,
) {
    match cmd {
        TurtleCommand::Turn { axis, sign } => {
            let base_degrees = first_arg.unwrap_or(state.angle) * sign;
            let degrees = if values.grow_angle {
                base_degrees * born
            } else {
                base_degrees
            };
            rotate_state(state, axis, degrees);
        }
        TurtleCommand::TurnAround => rotate_state(state, TurnAxis::Up, 180.0),
        TurtleCommand::RollAround => rotate_state(state, TurnAxis::Heading, 180.0),
        TurtleCommand::Step { divide } => {
            let factor = first_arg.unwrap_or(values.move_multiplier);
            if divide {
                state.step /= factor;
            } else {
                state.step *= factor;
            }
        }
        TurtleCommand::Width { divide } => {
            let base_factor = first_arg.unwrap_or(values.scale_multiplier);
            let factor = if values.grow_scale {
                base_factor.powf(born)
            } else {
                base_factor
            };
            if divide {
                state.width /= factor;
            } else {
                state.width *= factor;
            }
        }
        TurtleCommand::Angle => state.angle *= first_arg.unwrap_or(values.angle_multiplier),
        TurtleCommand::Tropism => {
            let base_strength = values.tropism * first_arg.unwrap_or(1.0);
            let strength = if values.grow_angle {
                base_strength * born
            } else {
                base_strength
            };
            apply_tropism(state, strength);
        }
        TurtleCommand::Level => {
            if let Some(left) = normalize(cross([0.0, 1.0, 0.0], state.heading)) {
                state.left = left;
                state.up = cross(state.heading, left);
            }
        }
        _ => {}
    }
}

fn push_branch(state: &mut TurtleState, stack: &mut Vec<TurtleState>, out: &mut Drawing) {
    stack.push(*state);
    state.origin = stack.len();
    state.path = NO_PATH;
    let parent = state.node;
    let at = out.branches[parent as usize].spawned;
    out.branches[parent as usize].spawned += 1;
    state.node = out.branches.len() as u32;
    out.branches.push(Branch {
        parent,
        at,
        spawned: 0,
        drawn: -1,
    });
}

fn return_to_origin(initial: TurtleState, stack: &[TurtleState], state: &mut TurtleState) {
    let origin = if state.origin == 0 {
        initial
    } else {
        stack.get(state.origin - 1).copied().unwrap_or(initial)
    };
    state.position = origin.position;
    state.heading = origin.heading;
    state.left = origin.left;
    state.up = origin.up;
    state.path = NO_PATH;
}

fn build_initial_state(values: &Values) -> TurtleState {
    TurtleState {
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
        node: 0,
    }
}

fn build_initial_builtins(input: &TurtleInput) -> [f64; Builtin::COUNT] {
    let values = input.values;
    let mut builtins = [0.0; Builtin::COUNT];
    builtins[Builtin::Growth as usize] = input.growth;
    builtins[Builtin::Move as usize] = values.step;
    builtins[Builtin::Rotate as usize] = values.angle;
    builtins[Builtin::Scale as usize] = values.scale;
    builtins[Builtin::Total as usize] = input.derived.items.len() as f64;
    builtins
}

fn reset_drawing(out: &mut Drawing) {
    out.frames.clear();
    out.paths.clear();
    out.length = 0.0;
    out.branches.clear();
    out.branches.push(Branch {
        parent: 0,
        at: 0,
        spawned: 0,
        drawn: -1,
    });
}

pub(crate) fn interpret_turtle(input: &TurtleInput, out: &mut Drawing) {
    let values = input.values;
    reset_drawing(out);
    let initial = build_initial_state(values);
    let mut state = initial;
    let mut stack: Vec<TurtleState> = Vec::new();
    let mut builtins = build_initial_builtins(input);
    let mut args_buf: Vec<f64> = Vec::new();
    let mut skip: Option<usize> = None;
    for (index, item) in input.derived.items.iter().enumerate() {
        if let Some(depth) = skip {
            skip = advance_skip(item.symbol, depth, &mut stack, &mut state);
            continue;
        }
        let born = birth_progress(input.growth, item.level);
        let args = resolve_item_args(
            input,
            item,
            index,
            born,
            &state,
            &mut builtins,
            &mut args_buf,
        );
        if contains_ascii_symbol(&input.module_symbols, item.symbol) {
            record_module_frame(out, &state, item, args, born, values.grow_scale);
            continue;
        }
        if contains_ascii_symbol(&input.pen_symbols, item.symbol) {
            state.pen = Some(item.symbol);
            state.pen_root = state.distance;
            state.path = NO_PATH;
            continue;
        }
        let Some(cmd) = find_command(item.symbol) else {
            continue;
        };
        match cmd {
            TurtleCommand::Forward { .. }
            | TurtleCommand::Offset { .. }
            | TurtleCommand::MoveTo { .. } => {
                apply_move_command(cmd, args, born, values.grow_move, &mut state, out);
            }
            TurtleCommand::Return => return_to_origin(initial, &stack, &mut state),
            TurtleCommand::Push => push_branch(&mut state, &mut stack, out),
            TurtleCommand::Pop => {
                if let Some(restored) = stack.pop() {
                    state = restored;
                }
            }
            TurtleCommand::Cut => skip = Some(0),
            _ => apply_orientation_command(cmd, args.first().copied(), born, values, &mut state),
        }
    }
    assign_routes(out);
}
