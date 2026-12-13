use crate::expr::model::{ExprError, Token};

const OPERATORS: [&str; 16] = [
    "||", "&&", "==", "!=", "<=", ">=", "<", ">", "+", "-", "*", "/", "%", "!", "^", "=",
];

fn is_number_start(chars: &[char], index: usize) -> bool {
    let ch = chars[index];
    ch.is_ascii_digit() || (ch == '.' && chars.get(index + 1).is_some_and(char::is_ascii_digit))
}

fn read_number(chars: &[char], index: &mut usize) -> Result<Token, ExprError> {
    let start = *index;
    while *index < chars.len() && (chars[*index].is_ascii_digit() || chars[*index] == '.') {
        *index += 1;
    }
    let has_exponent = *index < chars.len() && (chars[*index] == 'e' || chars[*index] == 'E');
    let has_exp_digit = chars
        .get(*index + 1)
        .is_some_and(|digit| digit.is_ascii_digit() || *digit == '-' || *digit == '+');
    if has_exponent && has_exp_digit {
        *index += 2;
        while *index < chars.len() && chars[*index].is_ascii_digit() {
            *index += 1;
        }
    }
    let text: String = chars[start..*index].iter().collect();
    let parsed = text.parse().map_err(|_| ExprError::BadNumber { text })?;
    Ok(Token::Num(parsed))
}

fn read_ident(chars: &[char], index: &mut usize) -> Token {
    let start = *index;
    while *index < chars.len()
        && (chars[*index].is_alphanumeric() || chars[*index] == '_' || chars[*index] == '.')
    {
        *index += 1;
    }
    Token::Ident(chars[start..*index].iter().collect())
}

fn read_string(chars: &[char], index: &mut usize, quote: char) -> Token {
    let start = *index + 1;
    *index += 1;
    while *index < chars.len() && chars[*index] != quote {
        *index += 1;
    }
    let text: String = chars[start..(*index).min(chars.len())].iter().collect();
    *index += 1;
    Token::Str(text)
}

fn read_operator(chars: &[char], index: &mut usize, ch: char) -> Result<Token, ExprError> {
    let end = chars.len().min(*index + 2);
    let rest: String = chars[*index..end].iter().collect();
    let operator = OPERATORS
        .iter()
        .copied()
        .find(|candidate| rest.starts_with(candidate))
        .ok_or(ExprError::UnexpectedChar { ch })?;
    *index += operator.len();
    Ok(Token::Op(operator))
}

pub(crate) fn tokenize(source: &str) -> Result<Vec<Token>, ExprError> {
    let chars: Vec<char> = source.chars().collect();
    let mut tokens = Vec::new();
    let mut index = 0;
    while index < chars.len() {
        let ch = chars[index];
        if ch.is_whitespace() {
            index += 1;
        } else if is_number_start(&chars, index) {
            tokens.push(read_number(&chars, &mut index)?);
        } else if ch.is_alphabetic() || ch == '_' {
            tokens.push(read_ident(&chars, &mut index));
        } else if ch == '\'' || ch == '"' {
            tokens.push(read_string(&chars, &mut index, ch));
        } else if ch == '(' {
            tokens.push(Token::Open);
            index += 1;
        } else if ch == ')' {
            tokens.push(Token::Close);
            index += 1;
        } else if ch == ',' {
            tokens.push(Token::Comma);
            index += 1;
        } else {
            tokens.push(read_operator(&chars, &mut index, ch)?);
        }
    }
    Ok(tokens)
}
