const INPUT: &str = include_str!("../../inputs/day03.txt");

fn main() {
    println!("{}", part1(INPUT));
}

fn part1(input: &str) -> u32 {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_1_square() {
        assert_eq!(part1("#...#\n.....\n.....\n.....\n#...#"), 1);
        assert_eq!(part1(".#..#\n.....\n.....\n.#..#\n....."), 1);
        assert_eq!(part1(".....\n.#..#\n.....\n.....\n.#..#"), 1);
        assert_eq!(part1(".....\n.##..\n.##..\n.....\n....."), 1);
        assert_eq!(part1("#.###\n.##.#\n##.##\n.#.#.\n.##.#"), 1);
    }

    #[test]
    fn part1_2_squares() {
        assert_eq!(part1("#..#\n.##.\n.##.\n#..#"), 2);
        assert_eq!(part1("#...#\n.....\n..#.#\n.....\n#.#.#"), 2);
        assert_eq!(
            part1("#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#"),
            2
        );
        assert_eq!(part1(".##..\n.##.#\n.....\n#.##.\n..##."), 2);
    }

    #[test]
    fn part1_5_squares() {
        assert_eq!(part1("#.#.#\n.....\n#.#.#\n.....\n#.#.#"), 5);
    }

    #[test]
    fn part1_30_squares() {
        assert_eq!(part1("#####\n#####\n#####\n#####\n#####"), 30);
    }
}
