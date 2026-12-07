use super::grammar::{Grammar, Module};
use super::num::{BUILTIN_COUNT, Builtin, Env};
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
    pub born: u32,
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
    pub generations: u32,
    pub truncated: bool,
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

pub(crate) fn derive(input: &DeriveInput) -> Derived {
    let grammar = input.grammar;
    let mut out = Derived::default();
    let mut builtins = base_builtins(input);
    for (i, module) in grammar.premise.iter().enumerate() {
        let id = mix(input.seed ^ 0x9e37_79b9_7f4a_7c15, i as u64);
        let rnd = f64::from(hash01(input.seed, id, 0x7a3d));
        builtins[Builtin::Born as usize] = 0.0;
        builtins[Builtin::Age as usize] = input.growth;
        builtins[Builtin::Rnd as usize] = rnd;
        let at = out.args.len() as u32;
        for a in &module.args {
            out.args.push(a.num.eval(&Env { builtins: &builtins, params: input.params, args: &[] }));
        }
        out.items.push(Item {
            symbol: module.symbol,
            born: 0,
            id,
            rnd,
            args_at: at,
            args_len: module.args.len() as u32,
            source: Source::Premise(i as u32),
        });
    }
    for generation in 1..=input.generations {
        let mut next = Derived { contexts: std::mem::take(&mut out.contexts), context_at: std::mem::take(&mut out.context_at), ..Derived::default() };
        let mut changed = false;
        for item in &out.items {
            let args = out.args(item);
            let Some(rule) = choose(grammar, item, args, generation, input, &mut builtins) else {
                let at = next.args.len() as u32;
                next.args.extend_from_slice(args);
                next.items.push(Item { args_at: at, ..*item });
                continue;
            };
            changed = true;
            let context = next.context_at.len() as u32;
            next.context_at.push((next.contexts.len() as u32, args.len() as u32));
            next.contexts.extend_from_slice(args);
            let r = &grammar.rules[rule];
            for (m, module) in r.successor.iter().enumerate() {
                let id = mix(item.id, (m as u64 + 1).wrapping_mul(0x2545_f491_4f6c_dd1d) ^ u64::from(generation));
                let rnd = f64::from(hash01(input.seed, id, 0x7a3d));
                builtins[Builtin::Born as usize] = f64::from(generation);
                builtins[Builtin::Age as usize] = input.growth - f64::from(generation);
                builtins[Builtin::Rnd as usize] = rnd;
                let at = next.args.len() as u32;
                for a in &module.args {
                    next.args.push(a.num.eval(&Env { builtins: &builtins, params: input.params, args }));
                }
                next.items.push(Item {
                    symbol: module.symbol,
                    born: generation,
                    id,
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
        next.generations = generation;
        let truncated = next.truncated;
        out = next;
        if !changed || truncated {
            break;
        }
    }
    out
}

fn base_builtins(input: &DeriveInput) -> [f64; BUILTIN_COUNT] {
    let mut b = [0.0; BUILTIN_COUNT];
    b[Builtin::Growth as usize] = input.growth;
    b[Builtin::Move as usize] = input.values[0];
    b[Builtin::Rotate as usize] = input.values[1];
    b[Builtin::Scale as usize] = input.values[2];
    b
}

fn choose(grammar: &Grammar, item: &Item, args: &[f64], generation: u32, input: &DeriveInput, builtins: &mut [f64; BUILTIN_COUNT]) -> Option<usize> {
    let candidates = grammar.rules_for(item.symbol)?;
    builtins[Builtin::Born as usize] = f64::from(item.born);
    builtins[Builtin::Age as usize] = input.growth - f64::from(item.born);
    builtins[Builtin::Rnd as usize] = item.rnd;
    let env = Env { builtins, params: input.params, args };
    let holds = |i: usize| {
        let r = &grammar.rules[i];
        r.params.len() == args.len() && r.condition.as_ref().is_none_or(|c| c.num.eval(&env) != 0.0)
    };
    let first = candidates.iter().copied().find(|&i| holds(i))?;
    if grammar.rules[first].weight.is_none() {
        return Some(first);
    }
    let weighted: Vec<usize> = candidates.iter().copied().filter(|&i| grammar.rules[i].weight.is_some() && holds(i)).collect();
    let total: f64 = weighted.iter().map(|&i| grammar.rules[i].weight.unwrap_or(0.0).max(0.0)).sum();
    if total <= 0.0 {
        return Some(first);
    }
    let pick = f64::from(hash01(input.seed, item.id, 0x5170 ^ u64::from(generation))) * total;
    let mut acc = 0.0;
    for &i in &weighted {
        acc += grammar.rules[i].weight.unwrap_or(0.0).max(0.0);
        if pick < acc {
            return Some(i);
        }
    }
    weighted.last().copied()
}

fn mix(a: u64, b: u64) -> u64 {
    let mut z = a ^ b.wrapping_mul(0x9e37_79b9_7f4a_7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}
