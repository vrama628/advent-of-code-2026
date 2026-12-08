use std::{collections::HashMap, io::stdin, num::ParseIntError, str::FromStr};

use thiserror::Error;

#[derive(Error, Debug)]
enum Error {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Parse int error: {0}")]
    ParseInt(#[from] ParseIntError),
    #[error("Malformed instructions")]
    MalformedInstructions,
}

type Coordinate = (isize, isize);
type Location = String;

#[derive(Clone)]
enum Instruction {
    At(Coordinate),
    From {
        offset: Coordinate,
        origin: Location,
    },
    Between {
        a: Location,
        b: Location,
    },
}

fn parse_coordinate(s: &str) -> Result<Coordinate, Error> {
    let (x, y) = s.split_once(',').ok_or(Error::MalformedInstructions)?;
    Ok((x.parse()?, y.parse()?))
}

impl FromStr for Instruction {
    type Err = Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if let Some(coordinate) = s.strip_prefix("at ") {
            Ok(Self::At(parse_coordinate(coordinate)?))
        } else if let Some((offset, origin)) = s.split_once(" from ") {
            Ok(Self::From {
                offset: parse_coordinate(offset)?,
                origin: origin.to_owned(),
            })
        } else if let Some(a_and_b) = s.strip_prefix("between ") {
            let (a, b) = a_and_b
                .split_once(" and ")
                .ok_or(Error::MalformedInstructions)?;
            Ok(Self::Between {
                a: a.to_owned(),
                b: b.to_owned(),
            })
        } else {
            Err(Error::MalformedInstructions)
        }
    }
}

struct Instructions(HashMap<String, Instruction>);

impl Instructions {
    fn parse_from_stdin() -> Result<Self, Error> {
        let map = stdin()
            .lines()
            .map(|line| {
                let line = line?;
                let (location, instruction) = line
                    .split_once(" is ")
                    .ok_or(Error::MalformedInstructions)?;
                Ok((location.to_owned(), instruction.parse::<Instruction>()?))
            })
            .collect::<Result<_, Error>>()?;
        Ok(Self(map))
    }

    // assumes the instructions are acyclic
    fn eval(&mut self, location: &str) -> Coordinate {
        match self.0[location].clone() {
            Instruction::At(coordinate) => coordinate,
            Instruction::From {
                offset: (dx, dy),
                origin,
            } => {
                let (x, y) = self.eval(&origin);
                let coordinate = (x + dx, y + dy);
                self.0
                    .insert(location.to_owned(), Instruction::At(coordinate));
                coordinate
            }
            Instruction::Between { a, b } => {
                let (ax, ay) = self.eval(&a);
                let (bx, by) = self.eval(&b);
                debug_assert_eq!((bx - ax) % 2, 0);
                debug_assert_eq!((by - ay) % 2, 0);
                let coordinate = (ax + ((bx - ax) / 2), ay + ((by - ay) / 2));
                self.0
                    .insert(location.to_owned(), Instruction::At(coordinate));
                coordinate
            }
        }
    }
}

fn main() -> Result<(), Error> {
    let mut instructions = Instructions::parse_from_stdin()?;
    let (x, y) = instructions.eval("SHOVEL");
    println!("{x},{y}");
    Ok(())
}
