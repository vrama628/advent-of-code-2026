use std::{collections::HashMap, io::stdin, ops::AddAssign};

const TOP_N: usize = 3;

fn main() {
    let mut frequencies: HashMap<usize, usize> = HashMap::new();
    for line in stdin().lines() {
        let id = line.unwrap().parse::<usize>().unwrap();
        frequencies.entry(id).or_default().add_assign(1);
    }
    let mut top_n = [(0usize, 0usize); TOP_N];
    for (id, frequency) in frequencies {
        // maintain top 3 in descending order of frequency
        let insertion_point =
            top_n.partition_point(|(_, top_frequency)| *top_frequency > frequency);
        if insertion_point < TOP_N {
            // insert
            top_n[insertion_point..].rotate_right(1);
            top_n[insertion_point] = (id, frequency)
        }
    }
    let product = top_n.iter().map(|&(id, _)| id).product::<usize>();
    println!("{product}");
}
