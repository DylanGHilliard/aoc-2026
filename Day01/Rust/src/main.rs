use std::collections::HashMap;
use std::fs;

fn main() {
    let input = fs::read_to_string("inputs/day01.txt").expect("could not read input file");

    let mut counts: HashMap<i64, usize> = HashMap::new();
    for (n, line) in input
        .lines()
        .enumerate()
        .filter(|(_, l)| !l.trim().is_empty())
    {
        let id: i64 = line
            .trim()
            .parse()
            .unwrap_or_else(|e| panic!("line {}: {:?} -> {}", n + 1, line, e));
        *counts.entry(id).or_insert(0) += 1;
    }

    let mut entries: Vec<(i64, usize)> = counts.into_iter().collect();

    entries.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let most: i64 = entries.iter().take(3).map(|&(id, _)| id).product();

    entries.sort_by(|a, b| a.1.cmp(&b.1).then(a.0.cmp(&b.0)));
    let least: i64 = entries.iter().take(3).map(|&(id, _)| id).product();

    println!("Most often:  {}", most);
    println!("Least often: {}", least);
}
