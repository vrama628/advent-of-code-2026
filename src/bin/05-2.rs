use std::{
    collections::{BTreeSet, VecDeque},
    io::stdin,
    str::FromStr,
};

use thiserror::Error;

#[derive(Error, Debug)]
enum Error {
    #[error("IO Error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Unable to parse button: {0}")]
    ButtonParse(#[from] ButtonParseError),
}

#[derive(Error, Debug)]
enum ButtonParseError {
    #[error("Expected button to begin and end with '[' and ']', but got {0}")]
    Brackets(String),
    #[error("Unparseable multiplier after '*': {0}")]
    Multiply(std::num::ParseIntError),
    #[error("Unparseable divisor after '/': {0}")]
    Divide(std::num::ParseIntError),
    #[error("Interior of brackets did not match any expected pattern: {0}")]
    UnrecognizedInterior(String),
}

enum Button {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Replace(Box<str>, Box<str>),
    Octal,
    Backspace,
}

impl FromStr for Button {
    type Err = ButtonParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let interior = s
            .strip_prefix('[')
            .and_then(|after_prefix| after_prefix.strip_suffix(']'))
            .ok_or_else(|| ButtonParseError::Brackets(s.to_owned()))?;
        if let Ok(append) = interior.parse::<usize>() {
            Ok(Button::Append(append))
        } else if let Some(multiply) = interior.strip_prefix('*') {
            let multiplier: usize = multiply.parse().map_err(ButtonParseError::Multiply)?;
            Ok(Button::Multiply(multiplier))
        } else if let Some(divide) = interior.strip_prefix('/') {
            let divisor: usize = divide.parse().map_err(ButtonParseError::Divide)?;
            Ok(Button::Divide(divisor))
        } else if let Some((a, b)) = interior.split_once("->") {
            debug_assert!(a.parse::<usize>().is_ok(), "expected {a} to be a number");
            debug_assert!(b.parse::<usize>().is_ok(), "expected {b} to be a number");
            Ok(Button::Replace(a.into(), b.into()))
        } else if interior == "oct" {
            Ok(Button::Octal)
        } else if interior == "bksp" {
            Ok(Button::Backspace)
        } else {
            Err(ButtonParseError::UnrecognizedInterior(interior.to_owned()))
        }
    }
}

impl Button {
    fn parse_input(input: &str) -> Result<Vec<Self>, ButtonParseError> {
        input.split(' ').map(str::parse).collect()
    }

    fn apply_inner(&self, n: usize) -> usize {
        match self {
            Button::Append(a) => {
                if n == 0 {
                    *a
                } else {
                    format!("{n}{a}")
                        .parse()
                        .expect("appending two usizes is parseable as a usize")
                }
            }
            Button::Multiply(a) => n * a,
            Button::Divide(a) => n / a,
            Button::Replace(a, b) => n
                .to_string()
                .replace(a.as_ref(), b)
                .parse()
                .expect("replacing digits of a usize is parseable as a usize"),
            Button::Octal => format!("{n:o}")
                .parse()
                .expect("octal representation of a usize is parseable as a usize"),
            Button::Backspace => n / 10,
        }
    }

    fn apply(&self, n: usize) -> usize {
        let applied = self.apply_inner(n);
        if applied > 9999 { n } else { applied }
    }
}

fn main() -> Result<(), Error> {
    let buttons = {
        let mut buf = String::new();
        stdin().read_line(&mut buf)?;
        Button::parse_input(buf.trim())?
    };

    // take next element from frontier
    // for each of its neighbors,
    // mark it as seen. If it wasn't already marked as seen, and
    // it's not already 3-deep, add it to the frontier.
    let mut frontier = VecDeque::from([(0, 0)]);
    let mut seen = BTreeSet::from([0]);
    while let Some((node, depth)) = frontier.pop_front() {
        for button in &buttons {
            let neighbor = button.apply(node);
            if seen.insert(neighbor) {
                frontier.push_back((neighbor, depth + 1))
            }
        }
    }

    let sum: usize = seen.into_iter().sum();
    println!("{sum}");
    Ok(())
}
