fn evaluate_rpn(tokens: Vec<&str>) -> f64 {
    let mut stack = Vec::new();
    for token in tokens {
        if let Ok(num) = token.parse::<f64>() {
            stack.push(num);
        } else {
            let b = stack.pop().unwrap();
            let a = stack.pop().unwrap();
            match token {
                "+" => stack.push(a + b),
                "-" => stack.push(a - b),
                "*" => stack.push(a * b),
                "/" => stack.push(a / b),
                _ => panic!("Unknown operator")
            }
        }
    }
    stack.pop().unwrap()
}

fn main() {
    let expr = vec!["3", "4", "+", "2", "*"]; // (3 + 4) * 2
    println!("RPN result: {}", evaluate_rpn(expr));
}
