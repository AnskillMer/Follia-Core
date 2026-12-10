//! Bounded arithmetic for the calculator. Only arithmetic tokens are accepted.
pub fn calculate(text: &str) -> Result<f64, &'static str> {
    if text.len() > 256 {
        return Err("Expression too long");
    }
    struct Parser<'a> {
        rest: &'a str,
    }
    impl Parser<'_> {
        fn take(&mut self, tokens: &str) -> Option<char> {
            self.rest = self.rest.trim_start();
            let ch = self.rest.chars().next()?;
            if tokens.contains(ch) {
                self.rest = &self.rest[ch.len_utf8()..];
                Some(ch)
            } else {
                None
            }
        }
        fn expression(&mut self, level: u8, depth: u8) -> Result<f64, &'static str> {
            if depth > 32 {
                return Err("Too many nested operations");
            }
            let mut number = if let Some(sign) = self.take("+-") {
                let value = self.expression(3, depth + 1)?;
                if sign == '-' {
                    -value
                } else {
                    value
                }
            } else if self.take("(").is_some() {
                let value = self.expression(0, depth + 1)?;
                self.take(")").ok_or("Missing closing parenthesis")?;
                value
            } else {
                self.rest = self.rest.trim_start();
                let end = self
                    .rest
                    .bytes()
                    .take_while(|c| c.is_ascii_digit() || *c == b'.')
                    .count();
                let number = self.rest[..end].parse().map_err(|_| "Enter a number")?;
                self.rest = &self.rest[end..];
                number
            };
            if self.take("%").is_some() {
                number /= 100.0;
            }
            loop {
                let tokens = match level {
                    0 => "+-*/×÷",
                    1 => "*/×÷",
                    _ => break,
                };
                let Some(op) = self.take(tokens) else { break };
                let rhs =
                    self.expression(if matches!(op, '+' | '-') { 1 } else { 2 }, depth + 1)?;
                number = match op {
                    '+' => number + rhs,
                    '-' => number - rhs,
                    '*' | '×' => number * rhs,
                    _ if rhs == 0.0 => return Err("Cannot divide by zero"),
                    _ => number / rhs,
                };
            }
            number
                .is_finite()
                .then_some(number)
                .ok_or("Result is out of range")
        }
    }
    let mut parser = Parser { rest: text };
    let result = parser.expression(0, 0)?;
    if parser.rest.trim().is_empty() {
        Ok(result)
    } else {
        Err("Unexpected input")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evaluates_precedence_signs_and_percent() {
        assert_eq!(calculate("3+2×(4-1)"), Ok(9.0));
        assert_eq!(calculate("12/3/2"), Ok(2.0));
        assert_eq!(calculate("-2 * 50%"), Ok(-1.0));
        assert_eq!(calculate("1--2"), Ok(3.0));
    }

    #[test]
    fn rejects_incomplete_and_unbounded_input() {
        for input in ["1/0", "(1+2", "2 3", "1.1.1", "sudo", &"(".repeat(60)] {
            assert!(calculate(input).is_err(), "{input}");
        }
    }
}
