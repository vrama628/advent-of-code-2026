use std::{
    collections::{BTreeMap, BTreeSet},
    io::stdin,
    num::ParseIntError,
};

use thiserror::Error;

#[derive(Error, Debug)]
enum Error {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Parse error")]
    ParseError,
    #[error("Parse int error: {0}")]
    ParseIntError(#[from] ParseIntError),
    #[error("No transform found")]
    NoTransformFound,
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

    /// returns nodes whose degree is exactly the given number
    fn nodes_of_degree(&self, degree: usize) -> impl Iterator<Item = usize> {
        self.0
            .iter()
            .filter_map(move |(&id, adjacencies)| (adjacencies.len() == degree).then_some(id))
    }

    /// assumes as a precondition that the graph contains this node
    fn neighbors(&self, node: usize) -> &BTreeSet<usize> {
        self.0.get(&node).expect("graph contains node")
    }

    /// returns the "open neighborhood" of the given set;
    /// the set of nodes that are adjacent to at least one vertex in the set,
    /// excluding nodes in the set itself.
    fn open_neighborhood(&self, nodes: impl Iterator<Item = usize>) -> BTreeSet<usize> {
        let nodes: BTreeSet<usize> = nodes.collect();
        let closed_neighborhood: BTreeSet<usize> = nodes
            .iter()
            .flat_map(|&node| self.neighbors(node))
            .copied()
            .collect();
        &closed_neighborhood - &nodes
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

type AssignedCoordinates = BTreeMap<usize, (isize, isize)>;

/// Populates the coordinates of `start` and the nodes reachable from it in `nodes_in_row`
/// into `assigned_coordinates`.
///
/// Assumes the following preconditions:
/// - `start` is at column 0.
/// - `start` together with the nodes reachable from it in `nodes_in_row` form a "path graph",
///   and all elements in this path graph are on row `row`.
/// Does not assume that `start` is in `nodes_in_row`, nor that `nodes_in_row` contains _all_
/// elements in the row (these non-assumptions are relevant when we populate the very first row).
///
/// Returns the last node we populated; i.e. the first node that did not have any
/// uassigned neighbors in `nodes_in_row`.
fn assign_coordinates_to_row(
    lights: &Lights,
    assigned_coordinates: &mut AssignedCoordinates,
    row: isize,
    nodes_in_row: &BTreeSet<usize>,
    start: usize,
) -> usize {
    let mut col = 0;
    let mut current = start;
    let clobbered = assigned_coordinates.insert(current, (row, col));
    debug_assert!(clobbered.is_none());
    while let Some(&next) = lights
        .neighbors(current)
        .intersection(&nodes_in_row)
        .filter(|neighbor| !assigned_coordinates.contains_key(neighbor))
        .next()
    {
        col += 1;
        current = next;
        let clobbered = assigned_coordinates.insert(current, (row, col));
        debug_assert!(clobbered.is_none())
    }
    current
}

/// before aligning to the specified coordinates for 1 2 and 3,
/// we first arrange all the nodes onto an arbitrarily-aligned grid
/// which we'll later transform to match up with the given alignment/orientation.
fn align_to_arbitrary_grid(lights: &Lights) -> AssignedCoordinates {
    let mut assigned_coordinates: AssignedCoordinates = BTreeMap::new();
    let corners = lights.nodes_of_degree(2).collect::<BTreeSet<_>>();
    let edges = lights.nodes_of_degree(3).collect::<BTreeSet<_>>();

    let mut row = 0;
    // `first_node_in_row` always points to the node at coordinate (row, 0).
    // To start, we arbitrarily pick one of the corners to be (0, 0).
    let mut first_node_in_row = *corners.first().expect("there are corners");

    // We start by populating coordinates for an entire edge, calling it row 0.

    // this `assign_coordinates_to_row` will terminate at the second corner
    // rather than tracing the entire perimeter, because the `edges` set excludes the corner nodes.
    let penultimate_node_in_first_row = assign_coordinates_to_row(
        lights,
        &mut assigned_coordinates,
        row,
        &edges,
        first_node_in_row,
    );
    // since `edges` excludes corners, `assign_coordinates_to_row` wouldn't have populated
    // the last node in this first row, so manually populate it now:
    let second_corner = lights
        .neighbors(penultimate_node_in_first_row)
        .intersection(&corners)
        .filter(|neighbor| !assigned_coordinates.contains_key(neighbor))
        .next()
        .expect("penultimate node in first row is adjacent to an unassigned corner");
    let clobbered =
        assigned_coordinates.insert(*second_corner, (row, assigned_coordinates.len() as isize));
    debug_assert!(clobbered.is_none());

    // now that we've populated the first row, we populate the subsequent rows one by one.

    loop {
        row += 1;
        let nodes_in_row = lights.open_neighborhood(assigned_coordinates.keys().copied());
        if nodes_in_row.is_empty() {
            // the open neighborhood of `assigned_coordinates` will be empty iff
            // `assigned_coordinates` contains all of the nodes in the graph,
            // i.e. we've finished assigning coordinates to all nodes.
            return assigned_coordinates;
        }
        first_node_in_row = *lights
            .neighbors(first_node_in_row)
            .intersection(&nodes_in_row)
            .next()
            .expect("row contains a node adjacent to the first node in the previous row");

        let last_in_row = assign_coordinates_to_row(
            lights,
            &mut assigned_coordinates,
            row,
            &nodes_in_row,
            first_node_in_row,
        );
        debug_assert!(edges.contains(&last_in_row) || corners.contains(&last_in_row));
    }
}

struct Transform {
    swap_axes: bool,
    // negations are done after applying swap_axes
    negate_row: bool,
    negate_col: bool,
    // translations are done after applying negations
    translate_row: isize,
    translate_col: isize,
}

impl Transform {
    fn apply(&self, (row, col): (isize, isize)) -> (isize, isize) {
        let (row, col) = if self.swap_axes {
            (col, row)
        } else {
            (row, col)
        };
        let row = if self.negate_row { -row } else { row };
        let col = if self.negate_col { -col } else { col };
        let row = row + self.translate_row;
        let col = col + self.translate_col;
        (row, col)
    }

    /// enumerates all possible flips/rotations with 0 translation
    fn all_orientations() -> Vec<Self> {
        [false, true]
            .into_iter()
            .flat_map(|swap_axes| {
                [false, true].into_iter().flat_map(move |negate_row| {
                    [false, true].into_iter().map(move |negate_col| Self {
                        swap_axes,
                        negate_row,
                        negate_col,
                        translate_row: 0,
                        translate_col: 0,
                    })
                })
            })
            .collect()
    }

    fn compute_from_examples(
        original: [(isize, isize); 3],
        transformed: [(isize, isize); 3],
    ) -> Result<Self, Error> {
        for orientation in Self::all_orientations() {
            let oriented_0 = orientation.apply(original[0]);
            let translate_row = transformed[0].0 - oriented_0.0;
            let translate_col = transformed[0].1 - oriented_0.1;
            let transform = Transform {
                translate_row,
                translate_col,
                ..orientation
            };
            debug_assert_eq!(transform.apply(original[0]), transformed[0]);
            let transformed_1 = transform.apply(original[1]);
            let transformed_2 = transform.apply(original[2]);
            if transformed_1 == transformed[1] && transformed_2 == transformed[2] {
                return Ok(transform);
            }
        }
        Err(Error::NoTransformFound)
    }
}

const ID_1_COORDINATES: (isize, isize) = (47, 30);
const ID_2_COORDINATES: (isize, isize) = (29, 59);
const ID_3_COORDINATES: (isize, isize) = (56, 35);

fn main() -> Result<(), Error> {
    let lights = parse_from_stdin()?;
    let assigned_coordinates = align_to_arbitrary_grid(&lights);

    let transform = Transform::compute_from_examples(
        [
            assigned_coordinates[&1],
            assigned_coordinates[&2],
            assigned_coordinates[&3],
        ],
        [ID_1_COORDINATES, ID_2_COORDINATES, ID_3_COORDINATES],
    )?;
    let transformed_2026 = transform.apply(assigned_coordinates[&2026]);
    println!("{},{}", transformed_2026.0, transformed_2026.1);

    Ok(())
}
