use crate::expr::model::{Expr, ExprError, Token};
use crate::expr::util::tokenize;
use crate::value::model::Value;
use std::f64::consts::{E, PI, TAU};

const LEVELS: [&[&str]; 6] = [
    &["||"],
    &["&&"],
    &["==", "!=", "="],
    &["<", ">", "<=", ">="],
    &["+", "-"],
    &["*", "/", "%"],
];

fn peek_token(tokens: &[Token], cursor: usize) -> Option<&Token> {
    tokens.get(cursor)
}

fn expect_token(tokens: &[Token], cursor: &mut usize, expected: Token) -> Result<(), ExprError> {
    if peek_token(tokens, *cursor) == Some(&expected) {
        *cursor += 1;
        Ok(())
    } else {
        Err(ExprError::ExpectedToken {
            expected: format!("{expected:?}"),
        })
    }
}

fn resolve_ident(name: String) -> Expr {
    match name.as_str() {
        "true" => Expr::Literal(Value::Bool(true)),
        "false" => Expr::Literal(Value::Bool(false)),
        "pi" | "PI" => Expr::Literal(Value::Number(PI)),
        "tau" | "TAU" => Expr::Literal(Value::Number(TAU)),
        "e" => Expr::Literal(Value::Number(E)),
        "phi" => Expr::Literal(Value::Number((1.0 + 5.0_f64.sqrt()) * 0.5)),
        _ => Expr::Var(name),
    }
}

fn parse_call_args(tokens: &[Token], cursor: &mut usize) -> Result<Vec<Expr>, ExprError> {
    let mut args = Vec::new();
    if peek_token(tokens, *cursor) == Some(&Token::Close) {
        expect_token(tokens, cursor, Token::Close)?;
        return Ok(args);
    }
    loop {
        args.push(parse_binary(tokens, cursor, 0)?);
        if peek_token(tokens, *cursor) != Some(&Token::Comma) {
            break;
        }
        *cursor += 1;
    }
    expect_token(tokens, cursor, Token::Close)?;
    Ok(args)
}

fn parse_primary(tokens: &[Token], cursor: &mut usize) -> Result<Expr, ExprError> {
    let token = peek_token(tokens, *cursor)
        .cloned()
        .ok_or(ExprError::UnexpectedEnd)?;
    *cursor += 1;
    match token {
        Token::Num(number) => Ok(Expr::Literal(Value::Number(number))),
        Token::Str(text) => Ok(Expr::Literal(Value::Text(text))),
        Token::Open => {
            let inner = parse_binary(tokens, cursor, 0)?;
            expect_token(tokens, cursor, Token::Close)?;
            Ok(inner)
        }
        Token::Ident(name) => {
            if peek_token(tokens, *cursor) == Some(&Token::Open) {
                *cursor += 1;
                let args = parse_call_args(tokens, cursor)?;
                return Ok(Expr::Call { name, args });
            }
            Ok(resolve_ident(name))
        }
        other => Err(ExprError::UnexpectedToken {
            token: format!("{other:?}"),
        }),
    }
}

fn parse_unary(tokens: &[Token], cursor: &mut usize) -> Result<Expr, ExprError> {
    match peek_token(tokens, *cursor) {
        Some(Token::Op("-")) => {
            *cursor += 1;
            Ok(Expr::Unary {
                op: '-',
                inner: Box::new(parse_unary(tokens, cursor)?),
            })
        }
        Some(Token::Op("!")) => {
            *cursor += 1;
            Ok(Expr::Unary {
                op: '!',
                inner: Box::new(parse_unary(tokens, cursor)?),
            })
        }
        Some(Token::Op("+")) => {
            *cursor += 1;
            parse_unary(tokens, cursor)
        }
        _ => parse_primary(tokens, cursor),
    }
}

fn parse_power(tokens: &[Token], cursor: &mut usize) -> Result<Expr, ExprError> {
    let base = parse_unary(tokens, cursor)?;
    if let Some(Token::Op("^")) = peek_token(tokens, *cursor) {
        *cursor += 1;
        let exponent = parse_power(tokens, cursor)?;
        return Ok(Expr::Call {
            name: "pow".into(),
            args: vec![base, exponent],
        });
    }
    Ok(base)
}

fn parse_binary(tokens: &[Token], cursor: &mut usize, level: usize) -> Result<Expr, ExprError> {
    if level == LEVELS.len() {
        return parse_power(tokens, cursor);
    }
    let mut left = parse_binary(tokens, cursor, level + 1)?;
    while let Some(Token::Op(operator)) = peek_token(tokens, *cursor) {
        let operator = *operator;
        if !LEVELS[level].contains(&operator) {
            break;
        }
        *cursor += 1;
        let right = parse_binary(tokens, cursor, level + 1)?;
        let normalized = if operator == "=" { "==" } else { operator };
        left = Expr::Binary {
            op: normalized,
            left: Box::new(left),
            right: Box::new(right),
        };
    }
    Ok(left)
}

pub(crate) fn parse_expr(source: &str) -> Result<Expr, ExprError> {
    let tokens = tokenize(source)?;
    let mut cursor = 0;
    let expr = parse_binary(&tokens, &mut cursor, 0)?;
    match tokens.get(cursor) {
        None => Ok(expr),
        Some(token) => Err(ExprError::UnexpectedTrailingToken {
            token: format!("{token:?}"),
            source_text: source.to_string(),
        }),
    }
}
