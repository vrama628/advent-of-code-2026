use std::{collections::BTreeSet, io::stdin, ops::Bound};

use itertools::Itertools;

/// Organized by row then column
struct Forest(Vec<BTreeSet<usize>>);

impl Forest {
    fn from_stdin() -> std::io::Result<Self> {
        let map = stdin().lines().process_results(|lines| {
            lines
                .map(|line| {
                    line.char_indices()
                        .filter_map(|(col, c)| (c == '#').then_some(col))
                        .collect()
                })
                .collect()
        })?;
        Ok(Self(map))
    }

    /// number of squares whose "uppermost" (or upper-left, if grid-aligned)
    /// corner is the specified coordinate.
    /// Finds all squares whose top-right (or top, if grid-aligned) edge
    /// lies in the quadrant to the lower-right of this coordinate,
    /// inclusive of horizontal such edges but exclusive of vertical ones.
    /// (including the vertical ones would cause double-counting)
    /// Assumes that there is a tree at the specified coordinate.
    fn count_squares_at_coordinate(&self, row1: usize, col1: usize) -> usize {
        let candidate_second_coordinates = (row1..self.0.len()).flat_map(|row2| {
            self.0[row2]
                .range((Bound::Excluded(col1), Bound::Unbounded))
                .map(move |&col2| (row2, col2))
        });
        candidate_second_coordinates
            .filter(|&(row2, col2)| {
                let row_diff = row2 - row1;
                let col_diff = col2 - col1;
                let row3 = row2 + col_diff;
                let col3 = col2.checked_sub(row_diff);
                let row4 = row1 + col_diff;
                let col4 = col1.checked_sub(row_diff);
                row3 < self.0.len()
                    && col3.is_some_and(|col3| self.0[row3].contains(&col3))
                    && row4 < self.0.len()
                    && col4.is_some_and(|col4| self.0[row4].contains(&col4))
            })
            .count()
    }

    fn count_all_squares(&self) -> usize {
        (0..self.0.len())
            .flat_map(|row| {
                self.0[row]
                    .iter()
                    .map(move |&col| self.count_squares_at_coordinate(row, col))
            })
            .sum()
    }
}

fn main() -> std::io::Result<()> {
    let forest = Forest::from_stdin()?;
    let squares = forest.count_all_squares();
    println!("{squares}");
    Ok(())
}
