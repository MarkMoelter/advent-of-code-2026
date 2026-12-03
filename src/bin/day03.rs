const INPUT: &str = include_str!("../../inputs/day03.txt");

fn main() {
    println!("{}", part1(INPUT));
}

fn part1(input: &str) -> u32 {
    let mut total: u32 = 0;
    let trees = parse_trees(input);

    for (i, row) in trees.iter().enumerate() {
        for (j, is_tree) in row.iter().enumerate() {
            // Handle not trees
            if !is_tree {
                continue;
            }

            // Bind k within the grid
            let room_right = row.len() - 1 - j;
            let room_down = trees.len() - 1 - i;
            let max_side = room_right.min(room_down);
            // Check different side lengths
            for k in 1..=max_side {
                if trees[i + k][j] && trees[i][j + k] && trees[i + k][j + k] {
                    total += 1;
                }
            }
        }
    }
    total
}

fn parse_trees(input: &str) -> Vec<Vec<bool>> {
    input
        .lines()
        .map(|line| line.chars().map(|c| c == '#').collect())
        .collect()

}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_square() {
        // 1 square
        assert_eq!(part1("#...#\n.....\n.....\n.....\n#...#"), 1);
        assert_eq!(part1(".#..#\n.....\n.....\n.#..#\n....."), 1);
        assert_eq!(part1(".....\n.#..#\n.....\n.....\n.#..#"), 1);
        assert_eq!(part1(".....\n.##..\n.##..\n.....\n....."), 1);
        assert_eq!(part1("#.###\n.##.#\n##.##\n.#.#.\n.##.#"), 1);

        // 2 squares
        assert_eq!(part1("#..#\n.##.\n.##.\n#..#"), 2);
        assert_eq!(part1("#...#\n.....\n..#.#\n.....\n#.#.#"), 2);
        assert_eq!(
            part1("#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#"),
            2
        );
        assert_eq!(part1(".##..\n.##.#\n.....\n#.##.\n..##."), 2);

        // 5 squares
        assert_eq!(part1("#.#.#\n.....\n#.#.#\n.....\n#.#.#"), 5);

        // 30 squares
        assert_eq!(part1("#####\n#####\n#####\n#####\n#####"), 30);
    }

    #[test]
    fn part1_30_squares() {
        assert_eq!(part1("#####\n#####\n#####\n#####\n#####"), 30);
    }
}
