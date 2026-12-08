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
            .parse::<usize>()?
            + 100000000000000;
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

    /// determines the character at the ith position of the hash
    fn resolve_char(&self, i: usize) -> char {
        if i < self.seed.len() {
            return self.seed.chars().nth(i).expect("if guard");
        }
        // the step-number on which this character would've been added;
        // which is also the length of this step's extension
        let step_number = ((1 + 8 * (i - self.seed.len())).isqrt() + 1) / 2;
        // the index at which this step's extension begins
        let beginning_of_extension = ((step_number - 1) * step_number) / 2 + self.seed.len();
        let offset_within_extension = i - beginning_of_extension;
        // the last index within the `step_number`-length region that this extension was
        // copied from
        let last_character_of_source = step_number * 2 - 2;
        // `offset_within_extension` goes forward from the beginning of the extension,
        // which corresponds to going backward from the end of the source region
        let original_index = last_character_of_source - offset_within_extension;
        self.resolve_char(original_index)
    }
}

fn main() -> Result<(), Error> {
    let input = Input::parse_from_stdin()?;
    let word: String = (input.start - 1..input.start - 1 + input.length)
        .map(|i| input.resolve_char(i))
        .collect();
    println!("{word}");
    Ok(())
}
