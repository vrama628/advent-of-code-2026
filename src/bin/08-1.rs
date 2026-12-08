use std::{io::stdin, num::ParseIntError};

use thiserror::Error;

#[derive(Error, Debug)]
enum Error {
    #[error("IO Error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Parse error")]
    ParseError,
    #[error("Parse int error")]
    ParseIntError(#[from] ParseIntError),
}

struct Input {
    seed: String,
    start: usize,
    length: usize,
}

impl Input {
    fn parse_from_stdin() -> Result<Self, Error> {
        let mut lines = stdin().lines();
        let seed = lines
            .next()
            .ok_or(Error::ParseError)??
            .strip_prefix("Seed: ")
            .ok_or(Error::ParseError)?
            .to_owned();
        let start = lines
            .next()
            .ok_or(Error::ParseError)??
            .strip_prefix("Password start: ")
            .ok_or(Error::ParseError)?
            .parse()?;
        let length = lines
            .next()
            .ok_or(Error::ParseError)??
            .strip_prefix("Password length: ")
            .ok_or(Error::ParseError)?
            .parse()?;
        Ok(Input {
            seed,
            start,
            length,
        })
    }
}

fn main() -> Result<(), Error> {
    let Input {
        seed,
        start,
        length,
    } = Input::parse_from_stdin()?;
    let mut s = seed;
    for n in 0.. {
        if start + length <= s.len() {
            println!("{}", &s[start - 1..start - 1 + length]);
            break;
        }
        let extension: String = s[n..n + (n + 1)].chars().rev().collect();
        s.push_str(&extension);
    }
    Ok(())
}
