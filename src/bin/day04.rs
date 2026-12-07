const INPUT: &str = include_str!("../../inputs/day04.txt");

fn main() {
    println!("{}", part1(INPUT))
}

fn part1(input: &str) -> usize {
    todo!()
}

/// Returns the length of the shortest repeating pattern for one barcode
///
/// A `?` in the barcode matches any color.
fn shortest_pattern(barcode: &str) -> usize {
    todo!()
}

fn part2() {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &str = include_str!("../../inputs/day04-test.txt");

    #[test]
    fn part1_example() {
        assert_eq!(shortest_pattern("rgbrgbrgbr"), 3);
        assert_eq!(shortest_pattern("?rv"), 2);
        assert_eq!(shortest_pattern("o??v???y"), 5);
        assert_eq!(shortest_pattern("??bg?v??"), 4);
        assert_eq!(shortest_pattern("??b?????"), 1);
        assert_eq!(shortest_pattern("???"), 1);
        assert_eq!(part1(TEST_INPUT), 16);
    }
}
