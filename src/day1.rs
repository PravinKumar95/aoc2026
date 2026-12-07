use std::cmp::Reverse;
use std::collections::HashMap;
use std::fs;

fn top_least(mut entries: Vec<(usize, usize)>, count: u8) -> Vec<(usize, usize)> {
    entries.sort_by_key(|(_k, v)| *v);
    entries.truncate(count as usize);
    entries
}

fn top_most(mut entries: Vec<(usize, usize)>, count: u8) -> Vec<(usize, usize)> {
    entries.sort_by_key(|(_k, v)| Reverse(*v));
    entries.truncate(count as usize);
    entries
}

pub fn run() {
    let contents = fs::read_to_string("src/inputs/day1.txt").unwrap();
    let input: Vec<usize> = contents
        .lines()
        .map(|line| line.parse::<usize>().unwrap())
        .collect();

    let mut hash_map: HashMap<usize, usize> = HashMap::new();
    for num in input {
        hash_map
            .entry(num)
            .and_modify(|count| {
                *count += 1;
            })
            .or_insert(1);
    }
    let entries: Vec<(usize, usize)> = hash_map.into_iter().collect();

    let result1 = top_most(entries.clone(), 3)
        .iter()
        .fold(1, |acc, x| acc * x.0);

    let result2 = top_least(entries, 3).iter().fold(1, |acc, x| acc * x.0);
    println!("{:?}", result1);
    println!("{:?}", result2);
}
