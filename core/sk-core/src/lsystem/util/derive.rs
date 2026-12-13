use crate::lsystem::model::{
    Builtin, ContextSpan, DeriveInput, Derived, EvalEnv, Grammar, Item, Module, Source,
};
use crate::lsystem::util::{birth_progress, eval_num, find_rules_for};
use crate::noise::util::hash01;
use std::ops::Sub as _;

const MAX_ITEMS: usize = 400_000;

fn mix_hash(first: u64, second: u64) -> u64 {
    let mut state = first ^ second.wrapping_mul(0x9e37_79b9_7f4a_7c15);
    state = (state ^ (state >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    state = (state ^ (state >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    state ^ (state >> 31)
}

fn set_level_builtins(builtins: &mut [f64; Builtin::COUNT], growth: f64, level: u32, rnd: f64) {
    builtins[Builtin::Level as usize] = f64::from(level);
    builtins[Builtin::Born as usize] = birth_progress(growth, level);
    builtins[Builtin::Age as usize] = growth.sub(f64::from(level)).max(0.0);
    builtins[Builtin::Rnd as usize] = rnd;
}

pub(crate) fn read_item_args<'a>(derived: &'a Derived, item: &Item) -> &'a [f64] {
    &derived.args[item.args_at as usize..(item.args_at + item.args_len) as usize]
}

pub(crate) fn read_item_context<'a>(derived: &'a Derived, item: &Item) -> &'a [f64] {
    match item.source {
        Source::Rule { context, .. } => {
            let span = derived.context_at[context as usize];
            &derived.contexts[span.start as usize..(span.start + span.len) as usize]
        }
        Source::Premise(_) => &[],
    }
}

pub(crate) fn select_item_module<'g>(grammar: &'g Grammar, item: &Item) -> &'g Module {
    match item.source {
        Source::Premise(index) => &grammar.premise[index as usize],
        Source::Rule { rule, module, .. } => {
            &grammar.rules[rule as usize].successor[module as usize]
        }
    }
}

fn choose_rule(
    grammar: &Grammar,
    item: &Item,
    args: &[f64],
    input: &DeriveInput,
    builtins: &mut [f64; Builtin::COUNT],
) -> Option<usize> {
    let candidates = find_rules_for(grammar, item.symbol)?;
    set_level_builtins(builtins, input.growth, item.level, item.rnd);
    builtins[Builtin::Age as usize] = 0.0;
    let env = EvalEnv {
        builtins,
        params: input.params,
        args,
    };
    let matches_rule = |rule_index: usize| {
        let rule = &grammar.rules[rule_index];
        rule.params.len() == args.len()
            && rule
                .condition
                .as_ref()
                .is_none_or(|condition| eval_num(&condition.num, &env) != 0.0)
    };
    let first = candidates
        .iter()
        .copied()
        .find(|&rule_index| matches_rule(rule_index))?;
    if grammar.rules[first].weight.is_none() {
        return Some(first);
    }
    let total: f64 = candidates
        .iter()
        .copied()
        .filter(|&rule_index| matches_rule(rule_index))
        .filter_map(|rule_index| grammar.rules[rule_index].weight)
        .map(|weight| weight.max(0.0))
        .sum();
    if total <= 0.0 {
        return Some(first);
    }
    let pick = f64::from(hash01(input.seed, item.id, 0x5170)) * total;
    let mut acc = 0.0;
    let mut last = first;
    for &rule_index in candidates {
        if let Some(weight) = grammar.rules[rule_index].weight
            && matches_rule(rule_index)
        {
            acc += weight.max(0.0);
            last = rule_index;
            if pick < acc {
                return Some(rule_index);
            }
        }
    }
    Some(last)
}

fn expand_rule_item(
    rule_index: usize,
    item: &Item,
    args: &[f64],
    generation: u32,
    input: &DeriveInput,
    builtins: &mut [f64; Builtin::COUNT],
    next: &mut Derived,
) {
    let application = mix_hash(item.id, 0x51ed_270b_27b0_c3a1 ^ u64::from(generation));
    let rnd = f64::from(hash01(input.seed, application, 0x7a3d)) * 2.0 - 1.0;
    let context = next.context_at.len() as u32;
    next.context_at.push(ContextSpan {
        start: next.contexts.len() as u32,
        len: args.len() as u32,
    });
    next.contexts.extend_from_slice(args);
    set_level_builtins(builtins, input.growth, generation, rnd);
    let rule = &input.grammar.rules[rule_index];
    let mut inherited = false;
    for (module_index, module) in rule.successor.iter().enumerate() {
        let keeps = !inherited && module.symbol == item.symbol;
        inherited |= keeps;
        let args_at = next.args.len() as u32;
        for arg in &module.args {
            next.args.push(eval_num(
                &arg.num,
                &EvalEnv {
                    builtins: &*builtins,
                    params: input.params,
                    args,
                },
            ));
        }
        next.items.push(Item {
            symbol: module.symbol,
            level: if keeps { item.level } else { generation },
            id: mix_hash(application, module_index as u64 + 1),
            rnd,
            args_at,
            args_len: module.args.len() as u32,
            source: Source::Rule {
                rule: rule_index as u32,
                module: module_index as u32,
                context,
            },
        });
    }
}

fn advance_one_generation(
    input: &DeriveInput,
    out: &mut Derived,
    generation: u32,
    builtins: &mut [f64; Builtin::COUNT],
) -> bool {
    let mut next = Derived {
        contexts: std::mem::take(&mut out.contexts),
        context_at: std::mem::take(&mut out.context_at),
        items: Vec::with_capacity(out.items.len() * 2),
        args: Vec::with_capacity(out.args.len() * 2),
        truncated: false,
        generation,
        settled: false,
    };
    let mut changed = false;
    for item in &out.items {
        let args = read_item_args(out, item);
        let Some(rule_index) = choose_rule(input.grammar, item, args, input, builtins) else {
            let args_at = next.args.len() as u32;
            next.args.extend_from_slice(args);
            next.items.push(Item { args_at, ..*item });
            continue;
        };
        changed = true;
        expand_rule_item(
            rule_index, item, args, generation, input, builtins, &mut next,
        );
        if next.items.len() > MAX_ITEMS {
            next.truncated = true;
            break;
        }
    }
    let is_done = !changed || next.truncated;
    *out = next;
    out.settled = is_done;
    is_done
}

fn advance_generations(
    input: &DeriveInput,
    mut out: Derived,
    builtins: &mut [f64; Builtin::COUNT],
) -> Derived {
    if out.settled {
        out.generation = input.generations;
        return out;
    }
    for generation in out.generation + 1..=input.generations {
        if advance_one_generation(input, &mut out, generation, builtins) {
            break;
        }
    }
    out.generation = input.generations;
    out
}

pub(crate) fn derive_lsystem(input: &DeriveInput, from: Option<Derived>) -> Derived {
    let mut builtins = [0.0; Builtin::COUNT];
    builtins[Builtin::Growth as usize] = input.growth;
    builtins[Builtin::Move as usize] = input.values[0];
    builtins[Builtin::Rotate as usize] = input.values[1];
    builtins[Builtin::Scale as usize] = input.values[2];
    if let Some(previous) = from.filter(|derived| derived.generation <= input.generations) {
        return advance_generations(input, previous, &mut builtins);
    }
    let mut out = Derived {
        items: Vec::new(),
        args: Vec::new(),
        contexts: Vec::new(),
        context_at: Vec::new(),
        truncated: false,
        generation: 0,
        settled: false,
    };
    set_level_builtins(&mut builtins, input.growth, 0, 0.0);
    for (index, module) in input.grammar.premise.iter().enumerate() {
        let args_at = out.args.len() as u32;
        for arg in &module.args {
            out.args.push(eval_num(
                &arg.num,
                &EvalEnv {
                    builtins: &builtins,
                    params: input.params,
                    args: &[],
                },
            ));
        }
        out.items.push(Item {
            symbol: module.symbol,
            level: 0,
            id: mix_hash(input.seed ^ 0x9e37_79b9_7f4a_7c15, index as u64),
            rnd: 0.0,
            args_at,
            args_len: module.args.len() as u32,
            source: Source::Premise(index as u32),
        });
    }
    advance_generations(input, out, &mut builtins)
}
