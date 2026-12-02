use std::collections::HashMap;

const INPUT: &str = include_str!("../../inputs/day01.txt");

fn main() {
    println!("{}", part1(INPUT))
}

fn part1(input: &str) -> u64 {
    let mut counts: HashMap<u64, u32> = HashMap::new();
    for number in input.lines() {
        let n = number.parse::<u64>().expect("failed to parse value");
        *counts.entry(n).or_insert(0) += 1;
    }

    let mut entries: Vec<(u64, u32)> = counts.into_iter().collect();
    entries.sort_by(|a, b| b.1.cmp(&a.1));

    entries.iter().take(3).map(|(key, _count)| key).product()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../../inputs/day01-test.txt");

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 186276);
    }
}
