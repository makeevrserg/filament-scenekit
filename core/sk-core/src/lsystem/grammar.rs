use super::num::{Num, Scope, Uses};

#[derive(Debug, Clone)]
pub(crate) struct Arg {
    pub num: Num,
    pub uses: Uses,
}

#[derive(Debug, Clone)]
pub(crate) struct Module {
    pub symbol: char,
    pub args: Vec<Arg>,
    pub lazy: bool,
}

#[derive(Debug, Clone)]
pub(crate) struct Rule {
    pub predecessor: char,
    pub params: Vec<String>,
    pub condition: Option<Arg>,
    pub successor: Vec<Module>,
    pub weight: Option<f64>,
}

#[derive(Debug, Clone, Default)]
pub(crate) struct Grammar {
    pub premise: Vec<Module>,
    pub rules: Vec<Rule>,
    pub by_symbol: Vec<(char, Vec<usize>)>,
    pub derive_uses: Uses,
}

impl Grammar {
    pub(crate) fn parse(premise: &str, rules: &str, params: &[String]) -> Result<Self, String> {
        let premise = modules(premise, &Scope { args: &[], params })?;
        let mut parsed = Vec::new();
        for (n, line) in rules.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') || line.starts_with("//") {
                continue;
            }
            parsed.push(rule(line, params).map_err(|e| format!("rule line {}: {e}", n + 1))?);
        }
        let mut by_symbol: Vec<(char, Vec<usize>)> = Vec::new();
        for (i, r) in parsed.iter().enumerate() {
            match by_symbol.iter_mut().find(|(c, _)| *c == r.predecessor) {
                Some((_, list)) => list.push(i),
                None => by_symbol.push((r.predecessor, vec![i])),
            }
        }
        let mut grammar = Self { premise, rules: parsed, by_symbol, derive_uses: Uses::default() };
        let mut uses = Uses::default();
        let mut merge = |u: Uses| {
            uses.dynamic |= u.dynamic;
            uses.params |= u.params;
        };
        for r in &grammar.rules {
            if let Some(c) = &r.condition {
                merge(c.uses);
            }
        }
        for m in grammar.premise.iter().chain(grammar.rules.iter().flat_map(|r| r.successor.iter())) {
            if grammar.rules_for(m.symbol).is_some() {
                m.args.iter().for_each(|a| merge(a.uses));
            }
        }
        grammar.derive_uses = uses;
        Ok(grammar)
    }

    pub(crate) fn rules_for(&self, symbol: char) -> Option<&[usize]> {
        self.by_symbol.iter().find(|(c, _)| *c == symbol).map(|(_, l)| l.as_slice())
    }
}

fn rule(line: &str, params: &[String]) -> Result<Rule, String> {
    let chars: Vec<char> = line.chars().collect();
    let eq = split_equals(&chars).ok_or("rule needs `pred=succ`")?;
    let left: String = chars[..eq].iter().collect();
    let right: String = chars[eq + 1..].iter().collect();
    let (head, condition) = match top_level(&left, ':') {
        Some(i) => (left[..i].trim().to_string(), Some(left[i + 1..].trim().to_string())),
        None => (left.trim().to_string(), None),
    };
    let mut head_chars = head.chars();
    let predecessor = head_chars.next().ok_or("empty predecessor")?;
    let rest: String = head_chars.collect();
    let rest = rest.trim();
    let names: Vec<String> = if rest.is_empty() {
        Vec::new()
    } else {
        let inner = rest.strip_prefix('(').and_then(|r| r.strip_suffix(')')).ok_or_else(|| format!("bad predecessor {head}"))?;
        inner.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect()
    };
    let scope = Scope { args: &names, params };
    let condition = match condition {
        Some(c) if c.is_empty() => return Err("empty condition".into()),
        Some(c) => {
            let (num, uses) = Num::compile(&c, &scope)?;
            Some(Arg { num, uses })
        }
        None => None,
    };
    let (body, weight) = match top_level(&right, ':') {
        Some(i) => {
            let w = right[i + 1..].trim();
            (right[..i].to_string(), Some(w.parse::<f64>().map_err(|_| format!("bad weight {w}"))?))
        }
        None => (right, None),
    };
    Ok(Rule { predecessor, params: names.clone(), condition, successor: modules(&body, &scope)?, weight })
}

fn split_equals(chars: &[char]) -> Option<usize> {
    let mut depth = 0i32;
    for (i, &c) in chars.iter().enumerate() {
        match c {
            '(' => depth += 1,
            ')' => depth -= 1,
            '=' if depth == 0 => {
                let prev = if i > 0 { chars[i - 1] } else { ' ' };
                let next = chars.get(i + 1).copied().unwrap_or(' ');
                if !matches!(prev, '=' | '!' | '<' | '>') && next != '=' {
                    return Some(i);
                }
            }
            _ => {}
        }
    }
    None
}

fn top_level(text: &str, needle: char) -> Option<usize> {
    let mut depth = 0i32;
    for (i, c) in text.char_indices() {
        match c {
            '(' => depth += 1,
            ')' => depth -= 1,
            c if c == needle && depth == 0 => return Some(i),
            _ => {}
        }
    }
    None
}

pub(crate) fn modules(text: &str, scope: &Scope) -> Result<Vec<Module>, String> {
    let chars: Vec<char> = text.chars().filter(|c| !c.is_whitespace()).collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let symbol = chars[i];
        if symbol == '(' || symbol == ')' || symbol == ',' {
            return Err("unexpected parenthesis without a symbol".into());
        }
        i += 1;
        let mut args = Vec::new();
        if chars.get(i) == Some(&'(') {
            let mut depth = 0i32;
            let mut piece = i + 1;
            loop {
                let c = *chars.get(i).ok_or("unclosed parenthesis")?;
                match c {
                    '(' => depth += 1,
                    ')' => {
                        depth -= 1;
                        if depth == 0 {
                            let source: String = chars[piece..i].iter().collect();
                            if !source.is_empty() || !args.is_empty() {
                                args.push(source);
                            }
                            i += 1;
                            break;
                        }
                    }
                    ',' if depth == 1 => {
                        args.push(chars[piece..i].iter().collect());
                        piece = i + 1;
                    }
                    _ => {}
                }
                i += 1;
            }
        }
        let compiled: Vec<Arg> = args
            .iter()
            .map(|a| Num::compile(a, scope).map(|(num, uses)| Arg { num, uses }))
            .collect::<Result<_, _>>()
            .map_err(|e| format!("argument of {symbol}: {e}"))?;
        let lazy = compiled.iter().any(|a| a.uses.dynamic || a.uses.params);
        out.push(Module { symbol, args: compiled, lazy });
    }
    Ok(out)
}
