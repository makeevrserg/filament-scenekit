use super::grammar::{Grammar, Module};
use super::num::{BUILTIN_COUNT, Builtin, Env};
use super::turtle::birth_progress;
use crate::noise::hash01;

const MAX_ITEMS: usize = 400_000;

#[derive(Debug, Clone, Copy)]
pub(crate) enum Source {
    Premise(u32),
    Rule { rule: u32, module: u32, context: u32 },
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct Item {
    pub symbol: char,
    pub level: u32,
    pub id: u64,
    pub rnd: f64,
    pub args_at: u32,
    pub args_len: u32,
    pub source: Source,
}

#[derive(Debug, Clone, Default)]
pub(crate) struct Derived {
    pub items: Vec<Item>,
    pub args: Vec<f64>,
    pub contexts: Vec<f64>,
    pub context_at: Vec<(u32, u32)>,
    pub truncated: bool,
    pub generation: u32,
    pub settled: bool,
}

impl Derived {
    pub(crate) fn args(&self, item: &Item) -> &[f64] {
        &self.args[item.args_at as usize..(item.args_at + item.args_len) as usize]
    }

    pub(crate) fn context(&self, item: &Item) -> &[f64] {
        match item.source {
            Source::Rule { context, .. } => {
                let (at, len) = self.context_at[context as usize];
                &self.contexts[at as usize..(at + len) as usize]
            }
            Source::Premise(_) => &[],
        }
    }

    pub(crate) fn module<'g>(&self, grammar: &'g Grammar, item: &Item) -> &'g Module {
        match item.source {
            Source::Premise(i) => &grammar.premise[i as usize],
            Source::Rule { rule, module, .. } => &grammar.rules[rule as usize].successor[module as usize],
        }
    }
}

pub(crate) struct DeriveInput<'a> {
    pub grammar: &'a Grammar,
    pub generations: u32,
    pub growth: f64,
    pub seed: u64,
    pub params: &'a [f64],
    pub values: [f64; 3],
}

pub(crate) fn derive(input: &DeriveInput, from: Option<Derived>) -> Derived {
    let grammar = input.grammar;
    let mut builtins = [0.0; BUILTIN_COUNT];
    builtins[Builtin::Growth as usize] = input.growth;
    builtins[Builtin::Move as usize] = input.values[0];
    builtins[Builtin::Rotate as usize] = input.values[1];
    builtins[Builtin::Scale as usize] = input.values[2];
    if let Some(previous) = from.filter(|d| d.generation <= input.generations) {
        return advance(input, previous, &mut builtins);
    }
    let mut out = Derived::default();
    set_level(&mut builtins, input.growth, 0, 0.0);
    for (i, module) in grammar.premise.iter().enumerate() {
        let at = out.args.len() as u32;
        for a in &module.args {
            out.args.push(a.num.eval(&Env { builtins: &builtins, params: input.params, args: &[] }));
        }
        out.items.push(Item {
            symbol: module.symbol,
            level: 0,
            id: mix(input.seed ^ 0x9e37_79b9_7f4a_7c15, i as u64),
            rnd: 0.0,
            args_at: at,
            args_len: module.args.len() as u32,
            source: Source::Premise(i as u32),
        });
    }
    advance(input, out, &mut builtins)
}

fn advance(input: &DeriveInput, mut out: Derived, builtins: &mut [f64; BUILTIN_COUNT]) -> Derived {
    let grammar = input.grammar;
    if out.settled {
        out.generation = input.generations;
        return out;
    }
    for generation in out.generation + 1..=input.generations {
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
            let args = out.args(item);
            let Some(rule) = choose(grammar, item, args, input, builtins) else {
                let at = next.args.len() as u32;
                next.args.extend_from_slice(args);
                next.items.push(Item { args_at: at, ..*item });
                continue;
            };
            changed = true;
            let application = mix(item.id, 0x51ed_270b_27b0_c3a1 ^ u64::from(generation));
            let rnd = f64::from(hash01(input.seed, application, 0x7a3d)) * 2.0 - 1.0;
            let context = next.context_at.len() as u32;
            next.context_at.push((next.contexts.len() as u32, args.len() as u32));
            next.contexts.extend_from_slice(args);
            set_level(builtins, input.growth, generation, rnd);
            let r = &grammar.rules[rule];
            let mut inherited = false;
            for (m, module) in r.successor.iter().enumerate() {
                let keeps = !inherited && module.symbol == item.symbol;
                inherited |= keeps;
                let at = next.args.len() as u32;
                for a in &module.args {
                    next.args.push(a.num.eval(&Env { builtins: &*builtins, params: input.params, args }));
                }
                next.items.push(Item {
                    symbol: module.symbol,
                    level: if keeps { item.level } else { generation },
                    id: mix(application, m as u64 + 1),
                    rnd,
                    args_at: at,
                    args_len: module.args.len() as u32,
                    source: Source::Rule { rule: rule as u32, module: m as u32, context },
                });
            }
            if next.items.len() > MAX_ITEMS {
                next.truncated = true;
                break;
            }
        }
        let truncated = next.truncated;
        out = next;
        if !changed || truncated {
            out.settled = true;
            break;
        }
    }
    out.generation = input.generations;
    out
}

fn set_level(builtins: &mut [f64; BUILTIN_COUNT], growth: f64, level: u32, rnd: f64) {
    builtins[Builtin::Level as usize] = f64::from(level);
    builtins[Builtin::Born as usize] = birth_progress(growth, level);
    builtins[Builtin::Age as usize] = (growth - f64::from(level)).max(0.0);
    builtins[Builtin::Rnd as usize] = rnd;
}

fn choose(grammar: &Grammar, item: &Item, args: &[f64], input: &DeriveInput, builtins: &mut [f64; BUILTIN_COUNT]) -> Option<usize> {
    let candidates = grammar.rules_for(item.symbol)?;
    set_level(builtins, input.growth, item.level, item.rnd);
    builtins[Builtin::Age as usize] = 0.0;
    let env = Env { builtins, params: input.params, args };
    let holds = |i: usize| {
        let r = &grammar.rules[i];
        r.params.len() == args.len() && r.condition.as_ref().is_none_or(|c| c.num.eval(&env) != 0.0)
    };
    let first = candidates.iter().copied().find(|&i| holds(i))?;
    if grammar.rules[first].weight.is_none() {
        return Some(first);
    }
    let mut total = 0.0;
    for &i in candidates {
        if let Some(w) = grammar.rules[i].weight
            && holds(i)
        {
            total += w.max(0.0);
        }
    }
    if total <= 0.0 {
        return Some(first);
    }
    let pick = f64::from(hash01(input.seed, item.id, 0x5170)) * total;
    let mut acc = 0.0;
    let mut last = first;
    for &i in candidates {
        if let Some(w) = grammar.rules[i].weight
            && holds(i)
        {
            acc += w.max(0.0);
            last = i;
            if pick < acc {
                return Some(i);
            }
        }
    }
    Some(last)
}

fn mix(a: u64, b: u64) -> u64 {
    let mut z = a ^ b.wrapping_mul(0x9e37_79b9_7f4a_7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}
