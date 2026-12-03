const INPUT: &str = include_str!("../../inputs/day02.txt");

#[derive(Clone, Copy, PartialEq, Debug)]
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
    todo!()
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
