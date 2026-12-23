// https://adventofcode.com/2026/day/1

use std::collections::HashMap;
use std::fs;

fn main() {
    let input = fs::read_to_string("input_part2.txt").expect("failed to read input.txt");
    let mut counts: HashMap<i64, i64> = HashMap::new();

    for i in input.split_whitespace() {
        let id: i64 = i.parse().expect("invalid integer in input.txt");
        *counts.entry(id).or_insert(0) += 1;
    }

    let mut items: Vec<(i64, i64)> = counts.into_iter().collect();

    items.sort_by_key(|pair| pair.1);
    items.reverse();

    let len = items.len();
    
    let answer = items[len-1].0 * items[len-2].0 * items[len-3].0;
    println!("Answer: {}", answer);
}

// answer : 27766011