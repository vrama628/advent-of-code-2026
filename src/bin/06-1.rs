use std::{
    collections::{BTreeMap, BTreeSet},
    io::stdin,
    num::ParseIntError,
};

use itertools::Itertools;
use thiserror::Error;

#[derive(Error, Debug)]
enum Error {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Parse error")]
    ParseError,
    #[error("Parse int error: {0}")]
    ParseIntError(#[from] ParseIntError),
}

/// edges are maintained in both directions.
/// invariant: lights[a].contains(b) iff lights[b].contains(a)
struct Lights(BTreeMap<usize, BTreeSet<usize>>);

impl Lights {
    fn new() -> Self {
        Self(BTreeMap::new())
    }

    fn insert_edge(&mut self, a: usize, b: usize) -> bool {
        let newly_a = self.0.entry(a).or_default().insert(b);
        let newly_b = self.0.entry(b).or_default().insert(a);
        debug_assert_eq!(newly_a, newly_b);
        newly_a
    }

    fn remove_node(&mut self, node: usize) -> bool {
        let Some(neighbors) = self.0.remove(&node) else {
            return false;
        };
        for neighbor in neighbors {
            let removed_from_neighbor = self
                .0
                .get_mut(&neighbor)
                .expect("symmetry invariant")
                .remove(&node);
            debug_assert!(removed_from_neighbor, "symmetry invariant");
        }
        true
    }

    /// number of nodes in the graph
    fn order(&self) -> usize {
        self.0.len()
    }

    /// returns nodes whose degree is strictly less than the given number
    fn nodes_below_degree(&self, degree: usize) -> impl Iterator<Item = usize> {
        self.0
            .iter()
            .filter_map(move |(&id, adjacencies)| (adjacencies.len() < degree).then_some(id))
    }

    fn into_nodes(self) -> impl Iterator<Item = usize> {
        self.0.into_keys()
    }
}

fn parse_from_stdin() -> Result<Lights, Error> {
    let mut lights = Lights::new();
    for line in stdin().lines() {
        let line = line?;
        let (id, neighbors) = line.split_once('-').ok_or(Error::ParseError)?;
        let id: usize = id.parse()?;
        for neighbor in neighbors
            .split(',')
            .map(|neighbor| neighbor.parse::<usize>())
        {
            lights.insert_edge(id, neighbor?);
        }
    }
    Ok(lights)
}

fn main() -> Result<(), Error> {
    let mut lights = parse_from_stdin()?;
    while lights.order() > 1 {
        let to_remove = lights.nodes_below_degree(4).collect_vec();
        for node in to_remove {
            let removed = lights.remove_node(node);
            debug_assert!(removed);
        }
    }
    let [middle] = lights.into_nodes().collect_array().expect("graph shape");
    println!("{middle}");
    Ok(())
}
