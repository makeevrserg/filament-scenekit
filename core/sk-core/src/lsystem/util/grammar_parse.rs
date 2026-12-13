use crate::lsystem::model::{
    Arg, CompileScope, Grammar, LSystemError, Module, Rule, SymbolRuleGroup, Uses,
};
use crate::lsystem::util::compile_num;

fn find_rule_equals(chars: &[char]) -> Option<usize> {
    let mut depth = 0_i32;
    for (index, &ch) in chars.iter().enumerate() {
        match ch {
            '(' => depth += 1,
            ')' => depth -= 1,
            '=' if depth == 0 => {
                let prev = if index > 0 { chars[index - 1] } else { ' ' };
                let next = chars.get(index + 1).copied().unwrap_or(' ');
                if !matches!(prev, '=' | '!' | '<' | '>') && next != '=' {
                    return Some(index);
                }
            }
            _ => {}
        }
    }
    None
}

fn find_top_level(text: &str, needle: char) -> Option<usize> {
    let mut depth = 0_i32;
    for (index, ch) in text.char_indices() {
        match ch {
            '(' => depth += 1,
            ')' => depth -= 1,
            current if current == needle && depth == 0 => return Some(index),
            _ => {}
        }
    }
    None
}

fn extract_module_arg_texts(
    chars: &[char],
    index: &mut usize,
) -> Result<Vec<String>, LSystemError> {
    if chars.get(*index) != Some(&'(') {
        return Ok(Vec::new());
    }
    let mut args = Vec::new();
    let mut depth = 0_i32;
    let mut piece = *index + 1;
    loop {
        let ch = *chars.get(*index).ok_or(LSystemError::UnclosedParenthesis)?;
        match ch {
            '(' => depth += 1,
            ')' if depth == 1 => {
                let source: String = chars[piece..*index].iter().collect();
                if !source.is_empty() || !args.is_empty() {
                    args.push(source);
                }
                *index += 1;
                return Ok(args);
            }
            ')' => depth -= 1,
            ',' if depth == 1 => {
                args.push(chars[piece..*index].iter().collect());
                piece = *index + 1;
            }
            _ => {}
        }
        *index += 1;
    }
}

pub(crate) fn parse_modules(text: &str, scope: &CompileScope) -> Result<Vec<Module>, LSystemError> {
    let chars: Vec<char> = text.chars().filter(|ch| !ch.is_whitespace()).collect();
    let mut out = Vec::new();
    let mut index = 0;
    while index < chars.len() {
        let symbol = chars[index];
        if symbol == '(' || symbol == ')' || symbol == ',' {
            return Err(LSystemError::UnexpectedParenthesis);
        }
        index += 1;
        let arg_texts = extract_module_arg_texts(&chars, &mut index)?;
        let compiled: Vec<Arg> = arg_texts
            .iter()
            .map(|arg_text| {
                compile_num(arg_text, scope).map(|compiled_num| Arg {
                    num: compiled_num.num,
                    uses: compiled_num.uses,
                })
            })
            .collect::<Result<_, _>>()
            .map_err(|source| LSystemError::ModuleArgument {
                symbol,
                source: Box::new(source),
            })?;
        let lazy = compiled
            .iter()
            .any(|arg| arg.uses.dynamic || arg.uses.params);
        out.push(Module {
            symbol,
            args: compiled,
            lazy,
        });
    }
    Ok(out)
}

fn parse_predecessor_params(head: &str, rest: &str) -> Result<Vec<String>, LSystemError> {
    if rest.is_empty() {
        return Ok(Vec::new());
    }
    let inner = rest
        .strip_prefix('(')
        .and_then(|trimmed| trimmed.strip_suffix(')'))
        .ok_or_else(|| LSystemError::BadPredecessor {
            head: head.to_string(),
        })?;
    Ok(inner
        .split(',')
        .map(|item| item.trim().to_string())
        .filter(|item| !item.is_empty())
        .collect())
}

fn parse_rule(line: &str, params: &[String]) -> Result<Rule, LSystemError> {
    let chars: Vec<char> = line.chars().collect();
    let eq_index = find_rule_equals(&chars).ok_or(LSystemError::MissingRuleEquals)?;
    let left: String = chars[..eq_index].iter().collect();
    let right: String = chars[eq_index + 1..].iter().collect();
    let (head, condition_text) = match find_top_level(&left, ':') {
        Some(colon) => (
            left[..colon].trim().to_string(),
            Some(left[colon + 1..].trim().to_string()),
        ),
        None => (left.trim().to_string(), None),
    };
    let mut head_chars = head.chars();
    let predecessor = head_chars.next().ok_or(LSystemError::EmptyPredecessor)?;
    let rest: String = head_chars.collect();
    let names = parse_predecessor_params(&head, rest.trim())?;
    let scope = CompileScope {
        args: &names,
        params,
    };
    let condition = match condition_text {
        Some(text) if text.is_empty() => return Err(LSystemError::EmptyCondition),
        Some(text) => {
            let compiled = compile_num(&text, &scope)?;
            Some(Arg {
                num: compiled.num,
                uses: compiled.uses,
            })
        }
        None => None,
    };
    let (body, weight) = match find_top_level(&right, ':') {
        Some(colon) => {
            let text = right[colon + 1..].trim();
            let parsed = text.parse::<f64>().map_err(|_| LSystemError::BadWeight {
                text: text.to_string(),
            })?;
            (right[..colon].to_string(), Some(parsed))
        }
        None => (right, None),
    };
    let successor = parse_modules(&body, &scope)?;
    Ok(Rule {
        predecessor,
        params: names,
        condition,
        successor,
        weight,
    })
}

pub(crate) fn find_rules_for(grammar: &Grammar, symbol: char) -> Option<&[usize]> {
    grammar
        .by_symbol
        .iter()
        .find(|group| group.symbol == symbol)
        .map(|group| group.rule_indices.as_slice())
}

fn collect_derive_uses(grammar: &Grammar) -> Uses {
    let mut uses = Uses {
        dynamic: false,
        params: false,
        random: false,
    };
    for rule in &grammar.rules {
        if let Some(condition) = &rule.condition {
            uses.dynamic |= condition.uses.dynamic;
            uses.params |= condition.uses.params;
        }
    }
    let all_modules = grammar
        .premise
        .iter()
        .chain(grammar.rules.iter().flat_map(|rule| rule.successor.iter()));
    for module in all_modules {
        if find_rules_for(grammar, module.symbol).is_none() {
            continue;
        }
        for arg in &module.args {
            uses.dynamic |= arg.uses.dynamic;
            uses.params |= arg.uses.params;
        }
    }
    uses
}

pub(crate) fn parse_grammar(
    premise: &str,
    rules: &str,
    params: &[String],
) -> Result<Grammar, LSystemError> {
    let parsed_premise = parse_modules(premise, &CompileScope { args: &[], params })?;
    let mut parsed_rules = Vec::new();
    for (line_index, raw_line) in rules.lines().enumerate() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with("//") {
            continue;
        }
        let rule = parse_rule(line, params).map_err(|source| LSystemError::RuleLine {
            line: line_index + 1,
            source: Box::new(source),
        })?;
        parsed_rules.push(rule);
    }
    let mut by_symbol: Vec<SymbolRuleGroup> = Vec::new();
    for (rule_index, rule) in parsed_rules.iter().enumerate() {
        match by_symbol
            .iter_mut()
            .find(|group| group.symbol == rule.predecessor)
        {
            Some(group) => group.rule_indices.push(rule_index),
            None => by_symbol.push(SymbolRuleGroup {
                symbol: rule.predecessor,
                rule_indices: vec![rule_index],
            }),
        }
    }
    let mut grammar = Grammar {
        premise: parsed_premise,
        rules: parsed_rules,
        by_symbol,
        derive_uses: Uses {
            dynamic: false,
            params: false,
            random: false,
        },
    };
    grammar.derive_uses = collect_derive_uses(&grammar);
    Ok(grammar)
}
