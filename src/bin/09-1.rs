use std::io::stdin;

use itertools::Itertools;
use thiserror::Error;

#[derive(Error, Debug)]
enum Error {
    #[error("IO Error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Parse error")]
    ParseError,
}

enum Tile {
    Obstruction,
    Damaged,
    Vertical,
    Horizontal,
    CornerF,
    Corner7,
    CornerL,
    CornerJ,
}

impl TryFrom<char> for Tile {
    type Error = Error;

    fn try_from(c: char) -> Result<Self, Self::Error> {
        match c {
            '#' => Ok(Self::Obstruction),
            '.' => Ok(Self::Damaged),
            '|' => Ok(Self::Vertical),
            '-' => Ok(Self::Horizontal),
            'F' => Ok(Self::CornerF),
            '7' => Ok(Self::Corner7),
            'L' => Ok(Self::CornerL),
            'J' => Ok(Self::CornerJ),
            _ => Err(Error::ParseError),
        }
    }
}

const TOP: usize = 0;
const RIGHT: usize = 1;
const BOTTOM: usize = 2;
const LEFT: usize = 3;

impl Tile {
    fn base_print_time(&self) -> usize {
        match self {
            Tile::Obstruction | Tile::Damaged => 0,
            Tile::Vertical => 2,
            Tile::Horizontal => 3,
            Tile::CornerF => 5,
            Tile::Corner7 => 7,
            Tile::CornerL => 11,
            Tile::CornerJ => 13,
        }
    }

    /// Returns information about where this tile connects,
    /// in the order TOP, RIGHT, BOTTOM, LEFT.
    /// None means it's `Tile::Damaged`.
    fn connections(&self) -> Option<[bool; 4]> {
        match self {
            Tile::Obstruction => Some([false, false, false, false]),
            Tile::Damaged => None,
            Tile::Vertical => Some([true, false, true, false]),
            Tile::Horizontal => Some([false, true, false, true]),
            Tile::CornerF => Some([false, true, true, false]),
            Tile::Corner7 => Some([false, false, true, true]),
            Tile::CornerL => Some([true, true, false, false]),
            Tile::CornerJ => Some([true, false, false, true]),
        }
    }

    /// Deduces the shape of this tile from information about its neighbors
    /// (assumed to be in order TOP, RIGHT, BOTTOM, LEFT)
    /// if it's enough information to unambiguously deduce a shape;
    /// otherwise returns None.
    /// If Some is returned, its guaranteed to not be `Tile::Damaged`.
    fn deduce(mut neighbor_connections: [Option<bool>; 4]) -> Option<Self> {
        // if two neighbors are known to be disconnected, then we know the other two are connected;
        // assign those known-connections into any unknown positions in the array
        // to simplify the pattern matching later.
        let known_disconnected = neighbor_connections
            .iter()
            .filter(|c| matches!(c, Some(false)))
            .count();
        debug_assert!(
            known_disconnected <= 2,
            "no more than 2 neighbors can be disconnected"
        );
        if known_disconnected == 2 {
            for neighbor in &mut neighbor_connections {
                if neighbor.is_none() {
                    *neighbor = Some(true);
                }
            }
        };
        // logic is slightly duplicated with Tile::connections, could clean up
        match neighbor_connections {
            [Some(true), Some(true), _, _] => Some(Tile::CornerL),
            [Some(true), _, Some(true), _] => Some(Tile::Vertical),
            [Some(true), _, _, Some(true)] => Some(Tile::CornerJ),
            [_, Some(true), Some(true), _] => Some(Tile::CornerF),
            [_, Some(true), _, Some(true)] => Some(Tile::Horizontal),
            [_, _, Some(true), Some(true)] => Some(Tile::Corner7),
            _ => None,
        }
    }
}

struct Mainboard {
    rows: usize,
    cols: usize,
    tiles: Vec<Vec<Tile>>,
}

impl Mainboard {
    fn parse_from_stdin() -> Result<Self, Error> {
        let tiles = stdin()
            .lines()
            .map(|line| -> Result<Vec<Tile>, Error> {
                let line = line?;
                line.chars().map(|c| c.try_into()).collect()
            })
            .collect::<Result<Vec<_>, Error>>()?;
        let rows = tiles.len();
        debug_assert!(rows >= 1, "rows: {rows}");
        let cols = tiles[0].len();
        debug_assert!(tiles.iter().all(|row| row.len() == cols));
        Ok(Self { rows, cols, tiles })
    }

    /// Returns information about whether each of a tile's four neighbors are connected to
    /// it, in the order: TOP, RIGHT, BOTTOM, LEFT.
    /// None means unknown,
    /// Some(false) means known to be disconnected,
    /// Some(true) means known to be connected.
    fn neighbor_connections(&self, row: usize, col: usize) -> [Option<bool>; 4] {
        let top = if row == 0 {
            Some(false)
        } else {
            self.tiles[row - 1][col].connections().map(|c| c[BOTTOM])
        };
        let right = if col == self.cols - 1 {
            Some(false)
        } else {
            self.tiles[row][col + 1].connections().map(|c| c[LEFT])
        };
        let bottom = if row == self.rows - 1 {
            Some(false)
        } else {
            self.tiles[row + 1][col].connections().map(|c| c[TOP])
        };
        let left = if col == 0 {
            Some(false)
        } else {
            self.tiles[row][col - 1].connections().map(|c| c[RIGHT])
        };
        [top, right, bottom, left]
    }

    /// Replaces damaged tiles with specific trace shapes in all places where
    /// the shape is unambiguously deducible
    fn deduce(&mut self) {
        loop {
            let mut deduction_happened = false;
            for (row, col) in (0..self.rows).cartesian_product(0..self.cols) {
                if !matches!(self.tiles[row][col], Tile::Damaged) {
                    continue;
                }
                let neighbor_connections = self.neighbor_connections(row, col);
                if let Some(tile) = Tile::deduce(neighbor_connections) {
                    self.tiles[row][col] = tile;
                    deduction_happened = true;
                }
            }
            if !deduction_happened {
                return;
            }
        }
    }

    fn print_time(&self) -> usize {
        (0..self.rows)
            .cartesian_product(0..self.cols)
            .map(|(row, col)| {
                let position_factor = 1 + row + 1000 * col;
                self.tiles[row][col].base_print_time() * position_factor
            })
            .sum()
    }
}

fn main() -> Result<(), Error> {
    let mut mainboard = Mainboard::parse_from_stdin()?;
    mainboard.deduce();
    let print_time = mainboard.print_time();
    println!("{print_time}");
    Ok(())
}
