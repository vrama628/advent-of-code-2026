use std::{io::stdin, str::FromStr};

use itertools::Itertools;
use thiserror::Error;

#[derive(Error, Debug)]
enum Error {
    #[error("IO: {0}")]
    Io(#[from] std::io::Error),
    #[error("Unrecognized color character: {0}")]
    ColorParse(char),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Color {
    fn parse_char(c: char) -> Result<Option<Self>, Error> {
        match c {
            'r' => Ok(Some(Color::Red)),
            'o' => Ok(Some(Color::Orange)),
            'y' => Ok(Some(Color::Yellow)),
            'g' => Ok(Some(Color::Green)),
            'b' => Ok(Some(Color::Blue)),
            'v' => Ok(Some(Color::Violet)),
            '?' => Ok(None),
            _ => Err(Error::ColorParse(c)),
        }
    }
}

struct Barcode(Vec<Option<Color>>);

/// returns the least-upper-bound of `acc` and `chunk` if one exists, otherwise returns None
fn least_upper_bound<T: Copy + Eq>(
    mut acc: Vec<Option<T>>,
    chunk: &[Option<T>],
) -> Option<Vec<Option<T>>> {
    for (acc_elt, chunk_elt) in acc.iter_mut().zip(chunk) {
        match acc_elt {
            None => *acc_elt = *chunk_elt,
            Some(acc_value) => {
                if chunk_elt.is_some_and(|chunk_value| chunk_value != *acc_value) {
                    return None;
                }
            }
        }
    }
    Some(acc)
}

impl FromStr for Barcode {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let colors = s.chars().map(Color::parse_char).collect::<Result<_, _>>()?;
        Ok(Barcode(colors))
    }
}

impl Barcode {
    fn instructions(&self) -> usize {
        for length in 1.. {
            let init = vec![None; length];
            let viable_instructions = self.0.chunks(length).try_fold(init, least_upper_bound);
            if viable_instructions.is_some() {
                return length;
            }
        }
        unreachable!()
    }
}

fn main() -> Result<(), Error> {
    let total: usize = stdin()
        .lines()
        .map(|line| -> Result<usize, Error> {
            let barcode: Barcode = line?.parse()?;
            Ok(barcode.instructions())
        })
        .process_results(|instructionss| instructionss.sum())?;
    println!("{total}");
    Ok(())
}
