use std::{io::stdin, iter::once};

use itertools::Itertools;
use thiserror::Error;

#[derive(Clone, Copy)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl TryFrom<char> for Color {
    type Error = Error;

    fn try_from(c: char) -> Result<Self, Self::Error> {
        match c {
            'r' => Ok(Self::Red),
            'o' => Ok(Self::Orange),
            'y' => Ok(Self::Yellow),
            'g' => Ok(Self::Green),
            'b' => Ok(Self::Blue),
            'v' => Ok(Self::Violet),
            _ => Err(Error::ColorParse(c)),
        }
    }
}

impl Color {
    const N: isize = 6;

    fn distance(self, next: Self) -> isize {
        let diff = next as isize - self as isize;
        (diff - 1).rem_euclid(Self::N) + 1
    }

    /// Assuming you're currently on a Red,
    /// measures how submaximal (how much less than 6)
    /// the distance to travel to this color is
    fn submaximality_from_red(&self) -> isize {
        (-(*self as isize)).rem_euclid(Color::N)
    }
}

#[derive(Error, Debug)]
enum Error {
    #[error("IO: {0}")]
    Io(#[from] std::io::Error),
    #[error("Unrecognized color character: {0}")]
    ColorParse(char),
}

fn main() -> Result<(), Error> {
    let program = {
        let mut buf = String::new();
        stdin().read_line(&mut buf)?;
        buf.trim().to_owned()
    };
    let total_distance: isize = program
        .chars()
        .map(Color::try_from)
        .process_results(|colors| {
            once(Color::Red)
                .chain(colors.sorted_by_key(Color::submaximality_from_red))
                .tuple_windows()
                .map(|(a, b)| a.distance(b))
                .sum()
        })?;
    println!("{total_distance}");
    Ok(())
}
