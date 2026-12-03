use std::collections::HashSet;

const INPUT: &str = include_str!("../../inputs/day03.txt");

fn main() {
    println!("{}", part1(INPUT));
    println!("{}", part2(INPUT));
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

fn part2(input: &str) -> u32 {
    let mut total: u32 = 0;

    let trees: HashSet<(isize, isize)> = parse_trees(input)
        .iter()
        .enumerate()
        .flat_map(|(row, cells)| {
            cells.iter().enumerate().filter_map(move |(col, &is_tree)| {
                if is_tree {
                    Some((col as isize, row as isize))
                } else {
                    None
                }
            })
        })
        .collect();

    for (x1, y1) in &trees {
        for (x2, y2) in &trees {
            // Calculate the offset
            let dx = x2 - x1;
            let dy = y2 - y1;

            // Find the remaining corner positions after rotating the offset 90 degrees: (-dy, dx)
            let third_corner = (x1 + (-dy), y1 + dx);
            let fourth_corner = (x2 + (-dy), y2 + dx);

            let is_down_and_right = dx > 0 && dy > 0;
            let are_last_corners_trees =
                trees.contains(&third_corner) && trees.contains(&fourth_corner);

            if is_down_and_right && are_last_corners_trees {
                total += 1;
            }
        }
    }

    part1(input) + total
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
    fn part2_squares() {
        // 6 squares
        assert_eq!(part2("#...#\n.....\n.....\n.....\n#...#"), 1);
        assert_eq!(part2(".#...\n....#\n.....\n#....\n...#."), 1);
        assert_eq!(part2("..#..\n.....\n#...#\n.....\n..#.."), 1);
        assert_eq!(
            part2("....#..\n.......\n#......\n.......\n......#\n.......\n..#...."),
            1
        );

        // 6 squares
        assert_eq!(
            part2("#..#..#\n.......\n.......\n#..#..#\n.......\n.......\n#..#..#"),
            6
        );
        assert_eq!(
            part2("..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#.."),
            6
        );

        // 5 squares
        assert_eq!(part2("#.###\n.##.#\n##.##\n.#.#.\n.##.#"), 5);

        // 196 squares
        assert_eq!(
            part2("#######\n#######\n#######\n#######\n#######\n#######\n#######"),
            196
        );
    }
}
