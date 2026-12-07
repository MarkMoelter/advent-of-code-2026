const INPUT: &str = include_str!("../../inputs/day04.txt");

fn main() {
    println!("{}", part1(INPUT));
    println!("{}", part2(INPUT));
}

fn part1(input: &str) -> usize {
    let mut total: usize = 0;
    for barcode in input.lines() {
        total += shortest_pattern(barcode)
    }

    total
}

/// Returns the length of the shortest repeating pattern for one barcode
///
/// A `?` in the barcode matches any color.
fn shortest_pattern(barcode: &str) -> usize {
    (1..barcode.len())
        .find(|&p| fits(barcode, p))
        .unwrap_or(barcode.len())
}

fn fits(barcode: &str, p: usize) -> bool {
    let mut slots: Vec<Option<u8>> = vec![None; p];

    for (i, color) in barcode.bytes().enumerate() {
        if color == b'?' {
            continue;
        }

        match slots[i % p] {
            None => slots[i % p] = Some(color),
            Some(claimed) if claimed != color => return false,
            Some(_) => {}
        }
    }

    true
}

fn part2(input: &str) -> usize {
    let mut single_input = "".to_owned();

    for line in input.lines() {
        single_input.push_str(line);
    }

    part1(&single_input)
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

    #[test]
    fn part2_example() {
        assert_eq!(part2(include_str!("../../inputs/day04-p2-test.txt")), 16);
        assert_eq!(
            part2("rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r"),
            16
        );
    }
}
