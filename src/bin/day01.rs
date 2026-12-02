use std::{cmp::Reverse, collections::HashMap};

const INPUT: &str = include_str!("../../inputs/day01.txt");

fn main() {
    println!("{}", part1(INPUT));
    println!("{}", part2(INPUT));
}

fn part1(input: &str) -> u64 {
    top_product(input, 3, |entry| Reverse(entry.1))
}

fn part2(input: &str) -> u64 {
    top_product(input, 3, |entry| entry.1)
}

fn top_product<K, F>(input: &str, n: usize, comp_fn: F) -> u64
where
    K: Ord,
    F: FnMut(&(u64, u32)) -> K,
{
    let mut counts: HashMap<u64, u32> = HashMap::new();
    for number in input.lines() {
        let n = number.parse::<u64>().expect("failed to parse value");
        *counts.entry(n).or_insert(0) += 1;
    }

    let mut entries: Vec<(u64, u32)> = counts.into_iter().collect();
    entries.sort_by_cached_key(comp_fn);

    entries
        .into_iter()
        .take(n)
        .map(|(key, _count)| key)
        .product()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = include_str!("../../inputs/day01-test.txt");

    #[test]
    fn part1_example() {
        assert_eq!(part1(EXAMPLE), 186276);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(EXAMPLE), 193050);
    }
}
