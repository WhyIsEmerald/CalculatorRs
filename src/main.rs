use std::io;

fn main() {
    println!("Input an expression:");
    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");
    input = input.trim().to_string();
    print!("\nParsing expression into Tokens....");
    let tokens = tokenize(&input);
    println!("Tokens: {:?}", tokens);
    let rpn = shunting_yard(tokens);
    println!("RPN: {:?}", rpn);
    let result = evaluate_rpn(rpn);
    println!("Result: {}", result.unwrap());
}

#[derive(Debug)]
enum Token {
    Number(f64),
    Operator(String),
    Function(String),
    LeftParen,
    RightParen,
}

impl Token {
    fn precedence(&self) -> u8 {
        match self {
            Token::Operator(op) => match op.as_str() {
                "+" | "-" => 1,
                "*" | "/" => 2,
                "%" => 2,
                "^" => 3,
                _ => 0,
            },
            Token::Function(_) => 4,
            Token::LeftParen | Token::RightParen => 5,
            Token::Number(_) => 0,
        }
    }

    fn associativity(&self) -> &str {
        match self {
            Token::Operator(op) => match op.as_str() {
                "+" | "-" | "*" | "/" | "%" => "Left",
                "^" => "Right",
                _ => "None",
            },
            Token::Function(_) => "Left",
            _ => "None",
        }
    }
    fn arg_no(&self) -> usize {
        match self {
            Token::Function(func) => match func.as_str() {
                "sin" | "cos" | "tan" | "cosec" | "sec" | "cot" | "sqrt" => 1,
                _ => 0,
            },
            Token::Operator(op) => match op.as_str() {
                "+" | "-" | "*" | "/" | "%" | "^" => 2,
                _ => 0,
            },
            _ => 0,
        }
    }

    fn operate(&self, left: f64, right: f64) -> Option<f64> {
        match self {
            Token::Operator(op) => match op.as_str() {
                "+" => Some(left + right),
                "-" => Some(left - right),
                "*" => Some(left * right),
                "/" => Some(left / right),
                "%" => Some(left % right),
                "^" => Some(left.powf(right)),
                _ => None,
            },
            Token::Function(func) => match func.as_str() {
                "sin" => Some(left.sin()),
                "cos" => Some(left.cos()),
                "tan" => Some(left.tan()),
                "cosec" => Some(1.0 / left.sin()),
                "sec" => Some(1.0 / left.cos()),
                "cot" => Some(1.0 / left.tan()),
                "sqrt" => Some(left.sqrt()),
                _ => None,
            },
            _ => None,
        }
    }
}

fn tokenize(input: &str) -> Vec<Token> {
    fn push_stores(tokens: &mut Vec<Token>, num: &mut String, func: &mut String) {
        if !num.is_empty() {
            tokens.push(Token::Number(num.parse().unwrap()));
            num.clear();
        }
        if !func.is_empty() {
            tokens.push(Token::Function(func.to_string()));
            func.clear();
        }
    }
    let mut tokens = Vec::new();
    let chars = input.chars().peekable();
    let mut num = String::new();
    let mut func = String::new();
    for c in chars {
        match c {
            '0'..='9' | '.' => {
                if !func.is_empty() {
                    tokens.push(Token::Function(func.to_string()));
                    func.clear();
                }
                num.push(c);
            }
            '(' => {
                push_stores(&mut tokens, &mut num, &mut func);
                tokens.push(Token::LeftParen);
            }
            ')' => {
                push_stores(&mut tokens, &mut num, &mut func);
                tokens.push(Token::RightParen);
            }
            ' ' => {
                push_stores(&mut tokens, &mut num, &mut func);
            }
            '+' | '-' | '*' | '/' | '^' | '%' => {
                push_stores(&mut tokens, &mut num, &mut func);
                tokens.push(Token::Operator(c.to_string()));
            }
            _ => {
                func.push(c);
            }
        }
    }
    push_stores(&mut tokens, &mut num, &mut func);
    tokens
}

fn shunting_yard(input: Vec<Token>) -> Vec<Token> {
    let mut out: Vec<Token> = Vec::new();
    let mut stack: Vec<Token> = Vec::new();

    for t in input {
        match t {
            Token::Number(_) => out.push(t),
            Token::LeftParen => stack.push(t),
            Token::RightParen => {
                while let Some(top) = stack.last() {
                    if let Token::LeftParen = top {
                        stack.pop();
                        break;
                    } else {
                        out.push(stack.pop().unwrap());
                    }
                }
            }
            Token::Function(_) => {
                stack.push(t);
            }
            Token::Operator(_) => {
                while let Some(top) = stack.last() {
                    if let Token::Operator(_) = top {
                        if (top.precedence() > t.precedence())
                            || (top.precedence() == t.precedence() && top.associativity() == "Left")
                        {
                            out.push(stack.pop().unwrap());
                        } else {
                            break;
                        }
                    } else if let Token::Function(_) = top {
                        out.push(stack.pop().unwrap());
                    } else {
                        break;
                    }
                }
                stack.push(t);
            }
        };
    }

    while let Some(token) = stack.pop() {
        out.push(token);
    }

    out
}

fn evaluate_rpn(input: Vec<Token>) -> Option<f64> {
    let mut stack: Vec<f64> = Vec::new();
    for t in input {
        match t {
            Token::Number(num) => stack.push(num),
            Token::Operator(_) | Token::Function(_) => {
                let arg_count = t.arg_no();
                if arg_count > stack.len() {
                    return None;
                }
                if arg_count == 1 {
                    let operand = stack.pop().unwrap();
                    stack.push(t.operate(operand, 0.0).unwrap());
                } else if arg_count == 2 {
                    let right = stack.pop().unwrap();
                    let left = stack.pop().unwrap();
                    stack.push(t.operate(left, right).unwrap());
                }
            }
            _ => return None,
        }
    }
    if stack.len() == 1 {
        let mut x = stack.pop().unwrap();
        x = x * 10.0f64.powf(8.0);
        x = x.round() / 10.0f64.powf(8.0);
        Some(x)
    } else {
        return None;
    }
}
