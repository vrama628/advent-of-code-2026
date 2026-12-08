use std::{
    collections::{HashMap, HashSet},
    io::stdin,
    num::ParseFloatError,
    ops::{Index, IndexMut},
    str::FromStr,
};

use itertools::Itertools;
use thiserror::Error;

#[derive(Error, Debug)]
enum Error {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Parse int error: {0}")]
    ParseFloat(#[from] ParseFloatError),
    #[error("Malformed instructions")]
    MalformedInstructions,
}

type Coordinate = (f64, f64);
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
    // synthetic; never comes from input.
    // The dual of "between", so that we can rewrite instructions
    // to solve for their operands.
    // X extrapolates from A to B means X = B + (B-A)
    Extrapolate {
        from: Location,
        to: Location,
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

impl Instruction {
    fn all_conjugations(self, location: String) -> Vec<(String, Self)> {
        match &self {
            Instruction::At(_) => vec![(location, self)],
            Instruction::From { offset, origin } => vec![
                (location.clone(), self.clone()),
                (
                    origin.clone(),
                    Instruction::From {
                        offset: (-offset.0, -offset.1),
                        origin: location,
                    },
                ),
            ],
            Instruction::Between { a, b } => vec![
                (location.clone(), self.clone()),
                (
                    a.clone(),
                    Instruction::Extrapolate {
                        from: b.clone(),
                        to: location.clone(),
                    },
                ),
                (
                    b.clone(),
                    Instruction::Extrapolate {
                        from: a.clone(),
                        to: location.clone(),
                    },
                ),
            ],
            Instruction::Extrapolate { .. } => unimplemented!("will not come from input"),
        }
    }
}

fn parse_instructions_from_stdin() -> impl Iterator<Item = Result<(String, Instruction), Error>> {
    stdin().lines().map(|line| {
        let line = line?;
        let (location, instruction) = line
            .split_once(" is ")
            .ok_or(Error::MalformedInstructions)?;
        Ok((location.to_owned(), instruction.parse::<Instruction>()?))
    })
}

const INITIALIZATION_RANGE: f64 = 20_000.;
const LEARNING_RATE: f64 = 0.1;

struct Locations(HashMap<String, Coordinate>);

impl Locations {
    fn initialize(locations: impl IntoIterator<Item = String>) -> Self {
        Self(
            locations
                .into_iter()
                .map(|location| {
                    (
                        location,
                        (
                            rand::random::<f64>() * INITIALIZATION_RANGE,
                            rand::random::<f64>() * INITIALIZATION_RANGE,
                        ),
                    )
                })
                .collect(),
        )
    }

    fn target(&self, instruction: &Instruction) -> Coordinate {
        match instruction {
            Instruction::At(coords) => *coords,
            Instruction::From { offset, origin } => {
                let origin = self.0[origin];
                (origin.0 + offset.0, origin.1 + offset.1)
            }
            Instruction::Between { a, b } => {
                let a = self.0[a];
                let b = self.0[b];
                ((a.0 + b.0) / 2., (a.1 + b.1) / 2.)
            }
            Instruction::Extrapolate { from, to } => {
                let from = self.0[from];
                let to = self.0[to];
                (to.0 + (to.0 - from.0), to.1 + (to.1 - from.1))
            }
        }
    }
}

impl Index<&str> for Locations {
    type Output = Coordinate;

    fn index(&self, index: &str) -> &Self::Output {
        &self.0[index]
    }
}

impl IndexMut<&str> for Locations {
    fn index_mut(&mut self, index: &str) -> &mut Self::Output {
        self.0.get_mut(index).expect("valid location")
    }
}

fn main() -> Result<(), Error> {
    let instructions = parse_instructions_from_stdin().collect::<Result<Vec<_>, _>>()?;
    let locations = instructions
        .iter()
        .flat_map(|(location, instruction)| {
            let mut locations = vec![location.clone()];
            match instruction {
                Instruction::At(_) => (),
                Instruction::From { offset: _, origin } => locations.push(origin.clone()),
                Instruction::Between { a, b } => {
                    locations.push(a.clone());
                    locations.push(b.clone());
                }
                Instruction::Extrapolate { .. } => unreachable!("will not come from input"),
            }
            locations
        })
        .collect::<HashSet<String>>();
    let instructions = instructions
        .into_iter()
        .flat_map(|(location, instruction)| instruction.all_conjugations(location))
        .collect_vec();
    let mut locations = Locations::initialize(locations);

    for i in 0.. {
        for (location, instruction) in &instructions {
            let (x, y) = locations[location];
            let (target_x, target_y) = locations.target(instruction);
            let (error_x, error_y) = (x - target_x, y - target_y);
            locations[location] = (x - error_x * LEARNING_RATE, y - error_y * LEARNING_RATE);
        }

        if i % 1000 == 0 {
            let total_error: f64 = instructions
                .iter()
                .map(|(location, instruction)| {
                    let (x, y) = locations[location];
                    let (target_x, target_y) = locations.target(instruction);
                    (x - target_x).abs() + (y - target_y).abs()
                })
                .sum();
            if total_error < 0.1 {
                break;
            }
        }
    }
    let (x, y) = locations["X"];
    println!("{},{}", x.round(), y.round());
    Ok(())
}
