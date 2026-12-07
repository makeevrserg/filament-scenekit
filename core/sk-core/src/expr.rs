use crate::value::Value;

#[derive(Debug, Clone)]
pub(crate) enum Expr {
    Literal(Value),
    Var(String),
    Unary(char, Box<Expr>),
    Binary(&'static str, Box<Expr>, Box<Expr>),
    Call(String, Vec<Expr>),
}

pub(crate) fn parse(source: &str) -> Result<Expr, String> {
    let tokens = tokenize(source)?;
    let mut parser = Parser { tokens, at: 0 };
    let expr = parser.binary(0)?;
    match parser.tokens.get(parser.at) {
        None => Ok(expr),
        Some(token) => Err(format!("unexpected {token:?} in '{source}'")),
    }
}

#[derive(Debug, Clone, PartialEq)]
enum Token {
    Num(f64),
    Str(String),
    Ident(String),
    Op(&'static str),
    Open,
    Close,
    Comma,
}

const OPERATORS: [&str; 16] = ["||", "&&", "==", "!=", "<=", ">=", "<", ">", "+", "-", "*", "/", "%", "!", "^", "="];

fn tokenize(source: &str) -> Result<Vec<Token>, String> {
    let chars: Vec<char> = source.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
        } else if c.is_ascii_digit() || (c == '.' && chars.get(i + 1).is_some_and(char::is_ascii_digit)) {
            let start = i;
            while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
                i += 1;
            }
            if i < chars.len() && (chars[i] == 'e' || chars[i] == 'E') && chars.get(i + 1).is_some_and(|d| d.is_ascii_digit() || *d == '-' || *d == '+') {
                i += 2;
                while i < chars.len() && chars[i].is_ascii_digit() {
                    i += 1;
                }
            }
            let text: String = chars[start..i].iter().collect();
            out.push(Token::Num(text.parse().map_err(|_| format!("bad number {text}"))?));
        } else if c.is_alphabetic() || c == '_' {
            let start = i;
            while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '_' || chars[i] == '.') {
                i += 1;
            }
            out.push(Token::Ident(chars[start..i].iter().collect()));
        } else if c == '\'' || c == '"' {
            let start = i + 1;
            i += 1;
            while i < chars.len() && chars[i] != c {
                i += 1;
            }
            out.push(Token::Str(chars[start..i.min(chars.len())].iter().collect()));
            i += 1;
        } else if c == '(' {
            out.push(Token::Open);
            i += 1;
        } else if c == ')' {
            out.push(Token::Close);
            i += 1;
        } else if c == ',' {
            out.push(Token::Comma);
            i += 1;
        } else {
            let rest: String = chars[i..chars.len().min(i + 2)].iter().collect();
            let op = OPERATORS.iter().find(|op| rest.starts_with(**op)).ok_or_else(|| format!("unexpected '{c}'"))?;
            out.push(Token::Op(*op));
            i += op.len();
        }
    }
    Ok(out)
}

struct Parser {
    tokens: Vec<Token>,
    at: usize,
}

const LEVELS: [&[&str]; 6] = [&["||"], &["&&"], &["==", "!=", "="], &["<", ">", "<=", ">="], &["+", "-"], &["*", "/", "%"]];

impl Parser {
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.at)
    }

    fn binary(&mut self, level: usize) -> Result<Expr, String> {
        if level == LEVELS.len() {
            return self.power();
        }
        let mut left = self.binary(level + 1)?;
        while let Some(Token::Op(op)) = self.peek() {
            let op = *op;
            if !LEVELS[level].contains(&op) {
                break;
            }
            self.at += 1;
            let right = self.binary(level + 1)?;
            left = Expr::Binary(if op == "=" { "==" } else { op }, Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    fn power(&mut self) -> Result<Expr, String> {
        let base = self.unary()?;
        if let Some(Token::Op("^")) = self.peek() {
            self.at += 1;
            let exponent = self.power()?;
            return Ok(Expr::Call("pow".into(), vec![base, exponent]));
        }
        Ok(base)
    }

    fn unary(&mut self) -> Result<Expr, String> {
        match self.peek() {
            Some(Token::Op("-")) => {
                self.at += 1;
                Ok(Expr::Unary('-', Box::new(self.unary()?)))
            }
            Some(Token::Op("!")) => {
                self.at += 1;
                Ok(Expr::Unary('!', Box::new(self.unary()?)))
            }
            Some(Token::Op("+")) => {
                self.at += 1;
                self.unary()
            }
            _ => self.primary(),
        }
    }

    fn primary(&mut self) -> Result<Expr, String> {
        let token = self.peek().cloned().ok_or("expression ends early")?;
        self.at += 1;
        match token {
            Token::Num(n) => Ok(Expr::Literal(Value::Number(n))),
            Token::Str(s) => Ok(Expr::Literal(Value::Text(s))),
            Token::Open => {
                let inner = self.binary(0)?;
                self.expect(Token::Close)?;
                Ok(inner)
            }
            Token::Ident(name) => {
                if self.peek() == Some(&Token::Open) {
                    self.at += 1;
                    let mut args = Vec::new();
                    if self.peek() != Some(&Token::Close) {
                        loop {
                            args.push(self.binary(0)?);
                            if self.peek() == Some(&Token::Comma) {
                                self.at += 1;
                            } else {
                                break;
                            }
                        }
                    }
                    self.expect(Token::Close)?;
                    return Ok(Expr::Call(name, args));
                }
                Ok(match name.as_str() {
                    "true" => Expr::Literal(Value::Bool(true)),
                    "false" => Expr::Literal(Value::Bool(false)),
                    "pi" | "PI" => Expr::Literal(Value::Number(std::f64::consts::PI)),
                    "tau" | "TAU" => Expr::Literal(Value::Number(std::f64::consts::TAU)),
                    "e" => Expr::Literal(Value::Number(std::f64::consts::E)),
                    "phi" => Expr::Literal(Value::Number(1.618_033_988_749_895)),
                    _ => Expr::Var(name),
                })
            }
            other => Err(format!("unexpected {other:?}")),
        }
    }

    fn expect(&mut self, token: Token) -> Result<(), String> {
        if self.peek() == Some(&token) {
            self.at += 1;
            Ok(())
        } else {
            Err(format!("expected {token:?}"))
        }
    }
}

pub(crate) fn eval(expr: &Expr, vars: &dyn Fn(&str) -> Option<Value>) -> Result<Value, String> {
    match expr {
        Expr::Literal(v) => Ok(v.clone()),
        Expr::Var(name) => vars(name).ok_or_else(|| format!("unknown identifier {name}")),
        Expr::Unary(op, inner) => {
            let v = eval(inner, vars)?;
            Ok(if *op == '!' { Value::Bool(!v.truthy()) } else { Value::Number(-v.number()) })
        }
        Expr::Binary(op, a, b) => {
            let left = eval(a, vars)?;
            match *op {
                "&&" => return Ok(Value::Bool(left.truthy() && eval(b, vars)?.truthy())),
                "||" => return Ok(Value::Bool(left.truthy() || eval(b, vars)?.truthy())),
                _ => {}
            }
            let right = eval(b, vars)?;
            let (x, y) = (left.number(), right.number());
            Ok(match *op {
                "==" => Value::Bool(left.loose_eq(&right)),
                "!=" => Value::Bool(!left.loose_eq(&right)),
                "<" => Value::Bool(x < y),
                ">" => Value::Bool(x > y),
                "<=" => Value::Bool(x <= y),
                ">=" => Value::Bool(x >= y),
                "+" => Value::Number(x + y),
                "-" => Value::Number(x - y),
                "*" => Value::Number(x * y),
                "/" => Value::Number(x / y),
                _ => Value::Number(x - y * (x / y).floor()),
            })
        }
        Expr::Call(name, args) => call(name, args, vars),
    }
}

fn call(name: &str, args: &[Expr], vars: &dyn Fn(&str) -> Option<Value>) -> Result<Value, String> {
    if name == "if" {
        let [c, a, b] = args else { return Err("if takes 3 arguments".into()) };
        return eval(if eval(c, vars)?.truthy() { a } else { b }, vars);
    }
    let n: Vec<f64> = args.iter().map(|a| eval(a, vars).map(|v| v.number())).collect::<Result<_, _>>()?;
    let arity = |k: usize| if n.len() == k { Ok(()) } else { Err(format!("{name} takes {k} arguments")) };
    let v = match name {
        "remap" => {
            arity(5)?;
            let span = n[2] - n[1];
            let u = if span == 0.0 { f64::from(u8::from(n[0] >= n[1])) } else { ((n[0] - n[1]) / span).clamp(0.0, 1.0) };
            n[3] + u * (n[4] - n[3])
        }
        "pow" => {
            arity(2)?;
            n[0].powf(n[1])
        }
        "clamp" => {
            arity(3)?;
            if n[0] < n[1] {
                n[1]
            } else if n[0] > n[2] {
                n[2]
            } else {
                n[0]
            }
        }
        "lerp" | "mix" => {
            arity(3)?;
            n[0] + (n[1] - n[0]) * n[2]
        }
        "smoothstep" => {
            arity(3)?;
            let t = ((n[2] - n[0]) / (n[1] - n[0])).clamp(0.0, 1.0);
            t * t * (3.0 - 2.0 * t)
        }
        "min" => {
            arity(2)?;
            n[0].min(n[1])
        }
        "max" => {
            arity(2)?;
            n[0].max(n[1])
        }
        "mod" => {
            arity(2)?;
            n[0] - n[1] * (n[0] / n[1]).floor()
        }
        "atan2" => {
            arity(2)?;
            n[0].atan2(n[1])
        }
        "step" => {
            arity(2)?;
            if n[1] >= n[0] { 1.0 } else { 0.0 }
        }
        _ => {
            arity(1)?;
            let x = n[0];
            match name {
                "floor" => x.floor(),
                "ceil" => x.ceil(),
                "round" => x.round(),
                "abs" => x.abs(),
                "sqrt" if x < 0.0 => return Err("sqrt: the argument is negative".into()),
                "sqrt" => x.sqrt(),
                "sin" => x.sin(),
                "cos" => x.cos(),
                "tan" => x.tan(),
                "sign" => x.signum(),
                "fract" => x - x.floor(),
                "exp" => x.exp(),
                "log" => x.ln(),
                _ => return Err(format!("unknown function {name}")),
            }
        }
    };
    Ok(Value::Number(v))
}
