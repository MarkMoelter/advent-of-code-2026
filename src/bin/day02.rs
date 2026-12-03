use std::collections::HashMap;

const INPUT: &str = include_str!("../../inputs/day02.txt");

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Color {
    fn distance_to(self, other: Color) -> u64 {
        // Can only be between 1 and 6
        ((other as i32 - self as i32 - 1).rem_euclid(6) + 1) as u64
    }
}

impl TryFrom<char> for Color {
    type Error = String;
    fn try_from(c: char) -> Result<Self, Self::Error> {
        match c {
            'r' => Ok(Color::Red),
            'o' => Ok(Color::Orange),
            'y' => Ok(Color::Yellow),
            'g' => Ok(Color::Green),
            'b' => Ok(Color::Blue),
            'v' => Ok(Color::Violet),
            _ => Err(format!("invalid color: {c}")),
        }
    }
}

fn main() -> Result<(), String> {
    println!("{}", part1(INPUT)?);
    println!("{}", part2(INPUT)?);
    Ok(())
}

fn part1(input: &str) -> Result<u64, String> {
    let mut total: u64 = 0;
    let mut current_color: Color = Color::Red;
    for c in input.trim().chars() {
        let target = Color::try_from(c)?;

        total += current_color.distance_to(target);

        current_color = target;
    }
    Ok(total)
}

fn part2(input: &str) -> Result<u64, String> {
    let mut total: u64 = 0;
    let mut current_color: Color = Color::Red;
    let mut counts: HashMap<Color, u32> = HashMap::new();

    // Generate the counts of each color
    for c in input.trim().chars() {
        *counts.entry(Color::try_from(c)?).or_insert(0) += 1;
    }

    // Condition: loop while at least one value > 0 in the hashmap. When they all reach 0, we can exit
    while counts.values().any(|v| *v > 0) {
        let best_color = counts
            .iter()
            .filter(|(_, count)| **count > 0)
            .map(|(color, _count)| *color)
            .max_by_key(|c| current_color.distance_to(*c))
            .expect("expected a color");

        total += current_color.distance_to(best_color);
        current_color = best_color;

        let n = counts.get_mut(&best_color).expect("expected a color");
        *n -= 1
    }

    Ok(total)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1_example() {
        assert_eq!(part1("obbvb"), Ok(16));
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2("rybryb"), Ok(32));
        assert_eq!(part2("vrvbvg"), Ok(33));
        assert_eq!(part2("groovyyoyo"), Ok(55));
        assert_eq!(part2("roygbvroygbvroygbv"), Ok(103));
    }
}
