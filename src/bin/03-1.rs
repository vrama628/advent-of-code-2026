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

    /// number of squares whose top edge is the specified row
    fn count_squares_on_row(&self, row1_index: usize) -> usize {
        let row1 = &self.0[row1_index];
        row1.iter()
            .map(|col1| {
                row1.range((Bound::Excluded(col1), Bound::Unbounded))
                    .filter(|&col2| {
                        let side_length = col2 - col1;
                        let row2_index = row1_index + side_length;
                        if row2_index >= self.0.len() {
                            return false;
                        }
                        let row2 = &self.0[row2_index];
                        row2.contains(col1) && row2.contains(col2)
                    })
                    .count()
            })
            .sum()
    }

    fn count_all_squares(&self) -> usize {
        (0..self.0.len())
            .map(|row_index| self.count_squares_on_row(row_index))
            .sum()
    }
}

fn main() -> std::io::Result<()> {
    let forest = Forest::from_stdin()?;
    let squares = forest.count_all_squares();
    println!("{squares}");
    Ok(())
}
