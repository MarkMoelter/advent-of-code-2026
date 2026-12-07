use std::collections::HashSet;

const INPUT: &str = include_str!("../../inputs/day05.txt");
const MAX_DISPLAY: u64 = 9999;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Button {
    Append(u64),       // [A]
    Multiply(u64),     // [*A]
    Divide(u64),       // [/A]
    Replace(u64, u64), // [A->B]
    Oct,               // [oct]
    Remove,            // [bksp]
}

impl Button {
    fn press(self, current_value: u64) -> u64 {
        match self {
            Button::Multiply(a) => current_value * a,
            Button::Divide(a) => current_value / a,
            Button::Append(a) => {
                let mut new = current_value.to_string();
                new.push_str(&(a.to_string()));
                new.parse().expect("expected a number")
            }
            Button::Replace(from, to) => current_value
                .to_string()
                .replace(&from.to_string(), &to.to_string())
                .parse()
                .expect("expected a number"),
            Button::Oct => format!("{:o}", current_value)
                .parse()
                .expect("expected a number"),
            Button::Remove => current_value / 10,
        }
    }
}

impl TryFrom<&str> for Button {
    type Error = String;
    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let inner = value.trim_matches(['[', ']']);

        if inner == "oct" {
            return Ok(Button::Oct);
        } else if inner == "bksp" {
            return Ok(Button::Remove);
        }

        if let Some(number) = inner.strip_prefix('*') {
            let a = number
                .parse()
                .map_err(|e| format!("bad number in {value}: {e}"))?;
            return Ok(Button::Multiply(a));
        } else if let Some(number) = inner.strip_prefix('/') {
            let a = number
                .parse()
                .map_err(|e| format!("bad number in {value}: {e}"))?;
            if a == 0 {
                return Err(format!("number divide by zero: {value}"));
            }
            return Ok(Button::Divide(a));
        } else if let Some((from, to)) = inner.split_once("->") {
            let a = from
                .parse()
                .map_err(|e| format!("bad number in {value}: {e}"))?;
            let b = to
                .parse()
                .map_err(|e| format!("bad number in {value}: {e}"))?;

            return Ok(Button::Replace(a, b));
        } else if let Ok(a) = inner.parse::<u64>() {
            return Ok(Button::Append(a));
        } else {
            Err(format!("invalid button: {value}"))
        }
    }
}

fn main() {
    println!("{}", part1(INPUT, 3));
    println!("{}", part2(INPUT));
}

fn part1(input: &str, max_buttons: u64) -> u64 {
    let buttons = parse_buttons(input);
    let mut reached_numbers: HashSet<u64> = HashSet::from([0]);

    for _ in 0..max_buttons {
        let mut found: Vec<u64> = Vec::new();
        for num in reached_numbers.iter() {
            for button in buttons.iter() {
                found.push(button.press(*num));
            }
        }
        reached_numbers.extend(found);
    }

    reached_numbers.iter().sum()
}

fn part2(input: &str) -> u64 {
    let buttons = parse_buttons(input);
    let mut reached_numbers: HashSet<u64> = HashSet::from([0]);
    let mut to_visit: Vec<u64> = Vec::from([0]);

    while let Some(num) = to_visit.pop() {
        for button in buttons.iter() {
            let result = button.press(num);
            if result <= MAX_DISPLAY && reached_numbers.insert(result) {
                to_visit.push(result);
            }
        }
    }

    reached_numbers.iter().sum()
}

fn parse_buttons(input: &str) -> Vec<Button> {
    let buttons: Result<Vec<Button>, String> =
        input.split_whitespace().map(Button::try_from).collect();

    buttons.expect("a vector of buttons")
}

#[cfg(test)]
mod tests {

    use super::*;

    const TEST_INPUT: &str = include_str!("../../inputs/day05-test.txt");

    #[test]
    fn part1_simple() {
        assert_eq!(part1("[9] [/2]", 0), 0);
        assert_eq!(part1("[9] [/2]", 1), 9);
        assert_eq!(part1("[9] [/2]", 2), 112);
        assert_eq!(part1("[9] [/2]", 3), 1162);
    }

    #[test]
    fn part1_example() {
        assert_eq!(part1(TEST_INPUT, 3), 4268);
    }

    #[test]
    fn test_button_parsing() {
        assert_eq!(Button::try_from("[15]"), Ok(Button::Append(15)));
        assert_eq!(Button::try_from("[*9]"), Ok(Button::Multiply(9)));
        assert_eq!(Button::try_from("[/18]"), Ok(Button::Divide(18)));
        assert_eq!(Button::try_from("[7->0]"), Ok(Button::Replace(7, 0)));
        assert_eq!(Button::try_from("[oct]"), Ok(Button::Oct));
        assert_eq!(Button::try_from("[bksp]"), Ok(Button::Remove));
    }

    #[test]
    fn rejects_divide_by_zero() {
        assert!(Button::try_from("[/0]").is_err());
    }

    #[test]
    fn test_button_presses() {
        assert_eq!(Button::Append(22).press(1), 122);
        assert_eq!(Button::Multiply(11).press(123), 1353);
        assert_eq!(Button::Divide(11).press(110), 10);
        assert_eq!(Button::Remove.press(5), 0);
        assert_eq!(Button::Remove.press(5123), 512);
        assert_eq!(Button::Remove.press(0), 0);
        assert_eq!(Button::Replace(1, 0).press(101), 0);
        assert_eq!(Button::Oct.press(123), 173);
        assert_eq!(Button::Oct.press(173), 255);
    }

    #[test]
    fn part2_example() {
        assert_eq!(part2(TEST_INPUT), 35332647);
    }
}
