use std::{collections::HashMap, io::stdin, ops::AddAssign};

const BOTTOM_N: usize = 3;

fn main() {
    let mut frequencies: HashMap<usize, usize> = HashMap::new();
    for line in stdin().lines() {
        let id = line.unwrap().parse::<usize>().unwrap();
        frequencies.entry(id).or_default().add_assign(1);
    }
    let mut bottom_n = [(0usize, usize::MAX); BOTTOM_N];
    for (id, frequency) in frequencies {
        // maintain bottom 3 in ascending order of frequency
        let insertion_point =
            bottom_n.partition_point(|(_, bottom_frequency)| *bottom_frequency < frequency);
        if insertion_point < BOTTOM_N {
            // insert
            bottom_n[insertion_point..].rotate_right(1);
            bottom_n[insertion_point] = (id, frequency)
        }
    }
    let product = bottom_n.iter().map(|&(id, _)| id).product::<usize>();
    println!("{product}");
}
