use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
    num::ParseIntError,
    str::FromStr,
};

advent_of_code::solution!(5);

pub fn part_one(input: &str) -> Option<u64> {
    let operations = parse_input(input);
    Some(dijkstra(&operations, Some(3), None))
}

pub fn part_two(input: &str) -> Option<u64> {
    let operations = parse_input(input);
    Some(dijkstra(&operations, None, Some(4)))
}

fn dijkstra(operations: &[Op], max_cost: Option<u64>, max_digit_len: Option<u32>) -> u64 {
    // cost - value
    let mut to_visit_set = BinaryHeap::<Reverse<(u64, u64)>>::new();
    let mut visited_set = HashMap::new();
    let mut safe_counter = 100000;

    to_visit_set.push(Reverse((0, 0)));

    while let Some(Reverse((display, cost))) = to_visit_set.pop() {
        if let Some(mc) = max_cost
            && cost > mc
        {
            continue;
        }
        if safe_counter <= 0 {
            panic!("Safe counter stop.");
        }
        safe_counter -= 1;
        if visited_set.contains_key(&display) && visited_set[&display] <= cost {
            // Already have this value with a better or the same cost
            continue;
        }

        // Update display cost
        visited_set
            .entry(display)
            .and_modify(|v| *v = cost)
            .or_insert(cost);

        for op in operations {
            let next_display = op.apply_for(display);
            if max_digit_len.is_none() {
                // no max_digit_len set
                // always push
                to_visit_set.push(Reverse((next_display, cost + 1)));
            } else if let Some(md) = max_digit_len
                && next_display < 10_u64.pow(md)
            {
                // max_digit_len set
                // push numbers less then max_digit_len
                to_visit_set.push(Reverse((next_display, cost + 1)));
            }
        }
    }

    visited_set.keys().sum()
}

enum Op {
    Num(u64),
    Mult(u64),
    Div(u64),
    Rep(u64, u64),
    Oct(),
    Bks(),
}

fn parse_input(input: &str) -> Vec<Op> {
    input
        .trim_end()
        .split(" ")
        .map(|l| l.parse().expect("Expected command list"))
        .collect()
}

#[derive(Debug)]
#[allow(dead_code)]
enum ParseOpError {
    InvalidInt(ParseIntError),
    Custom(String),
}

// Allows `?` to automatically convert ParseIntError into ParseOpError
impl From<ParseIntError> for ParseOpError {
    fn from(err: ParseIntError) -> Self {
        ParseOpError::InvalidInt(err)
    }
}

impl From<String> for ParseOpError {
    fn from(err: String) -> Self {
        ParseOpError::Custom(err)
    }
}

impl FromStr for Op {
    type Err = ParseOpError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let chars: Vec<char> = s.chars().collect();
        let command_len = chars.len();
        match chars[1] {
            '*' => {
                let num_str: String = chars[2..command_len - 1].iter().collect();
                let num: u64 = num_str.parse()?;
                Ok(Op::Mult(num))
            }
            '/' => {
                let num_str: String = chars[2..command_len - 1].iter().collect();
                let num: u64 = num_str.parse()?;
                Ok(Op::Div(num))
            }
            'o' => Ok(Op::Oct()),
            'b' => Ok(Op::Bks()),
            _ => {
                // [A]
                // [A->B]
                if chars.contains(&'>') {
                    let pos = s
                        .find("->")
                        .ok_or_else(|| format!("Missing '->' in '{s}'"))?;
                    let first_string: String = chars[1..pos].iter().collect();
                    let first_num: u64 = first_string.parse()?;
                    let second_string: String = chars[pos + 2..command_len - 1].iter().collect();
                    let second_num: u64 = second_string.parse()?;
                    Ok(Op::Rep(first_num, second_num))
                } else {
                    let num_str: String = chars[1..command_len - 1].iter().collect();
                    let num: u64 = num_str.parse()?;
                    Ok(Op::Num(num))
                }
            }
        }
    }
}

impl Op {
    fn apply_for(&self, data: u64) -> u64 {
        match self {
            Op::Num(a) => data * 10 + a,
            Op::Mult(a) => data * a,
            Op::Div(a) => data / a,
            Op::Rep(a, b) => replace_digit(data, *a, *b),
            Op::Oct() => to_oct(data),
            Op::Bks() => data / 10,
        }
    }
}

fn replace_digit(mut number: u64, from: u64, to: u64) -> u64 {
    if number == 0 && from == 0 {
        return to;
    }

    let mut result = 0;
    let mut multiplier = 1;

    while number > 0 {
        let digit = number % 10;
        result += multiplier * (if digit == from { to } else { digit });
        multiplier *= 10;
        number /= 10;
    }

    result
}

fn to_oct(mut number: u64) -> u64 {
    let mut result = 0;
    let mut multiplier = 1;

    while number > 0 {
        result += (number % 8) * multiplier;
        multiplier *= 10;
        number /= 8;
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_num() {
        let result = Op::Num(3).apply_for(Op::Num(3).apply_for(0));
        assert_eq!(result, 33);
    }

    #[test]
    fn test_mult() {
        let result_0 = Op::Mult(11).apply_for(0);
        assert_eq!(result_0, 0);
        let result_1 = Op::Mult(11).apply_for(123);
        assert_eq!(result_1, 1353);
    }

    #[test]
    fn test_div() {
        let result_0 = Op::Div(7).apply_for(118);
        assert_eq!(result_0, 16);
        let result_1 = Op::Div(7).apply_for(result_0);
        assert_eq!(result_1, 2);
    }

    #[test]
    fn test_rep() {
        let result_0 = Op::Rep(1, 8).apply_for(101);
        assert_eq!(result_0, 808);
        let result_1 = Op::Rep(0, 8).apply_for(0);
        assert_eq!(result_1, 8);
    }

    #[test]
    fn test_oct() {
        let result_0 = Op::Oct().apply_for(123);
        assert_eq!(result_0, 173);
        let result_1 = Op::Oct().apply_for(173);
        assert_eq!(result_1, 255);
    }

    #[test]
    fn test_bks() {
        let result_0 = Op::Bks().apply_for(26);
        assert_eq!(result_0, 2);
        let result_1 = Op::Bks().apply_for(2);
        assert_eq!(result_1, 0);
    }

    #[test]
    fn test_parse_1() {
        let commands_str = "[9] [oct] [oct]";
        let commands = parse_input(commands_str);
        let mut display = 0;
        for command in commands {
            display = command.apply_for(display);
        }
        assert_eq!(display, 13);
    }

    #[test]
    fn test_parse_2() {
        let commands_str = "[9] [*9] [1->9]";
        let commands = parse_input(commands_str);
        let mut display = 0;
        for command in commands {
            display = command.apply_for(display);
        }
        assert_eq!(display, 89);
    }

    #[test]
    fn test_parse_3() {
        let commands_str = "[9] [/2] [*9]";
        let commands = parse_input(commands_str);
        let mut display = 0;
        for command in commands {
            display = command.apply_for(display);
        }
        assert_eq!(display, 36);
    }

    #[test]
    fn test_parse_4() {
        let commands_str = "[9] [*9] [bksp]";
        let commands = parse_input(commands_str);
        let mut display = 0;
        for command in commands {
            display = command.apply_for(display);
        }
        assert_eq!(display, 8);
    }

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file_input(
            "examples",
            DAY,
            "example_1.txt",
        ));
        assert_eq!(result, Some(4268));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file_input(
            "examples",
            DAY,
            "example_1.txt",
        ));
        assert_eq!(result, Some(35332647));
    }
}
