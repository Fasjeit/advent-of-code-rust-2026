use std::collections::HashMap;

advent_of_code::solution!(1);

pub fn part_one(input: &str) -> Option<u64> {
    let ids = input
        .trim_end()
        .lines()
        .map(|l| l.parse::<u64>().expect("Expected int sequence"));
    let mut map = HashMap::new();

    for id in ids {
        map.entry(id).and_modify(|e| *e += 1).or_insert(0);
    }

    let mut result = 1;

    for _i in 0..3 {
        let max_key_value = map
            .iter()
            .max_by_key(|&(_, v)| v)
            .expect("Expected max value exists");

        let max_key = *max_key_value.0;

        map.remove_entry(&max_key);
        result *= max_key;
    }

    Some(result)
}

pub fn part_two(input: &str) -> Option<u64> {
    let ids = input
        .trim_end()
        .lines()
        .map(|l| l.parse::<u64>().expect("Expected int sequence"));
    let mut map = HashMap::new();

    for id in ids {
        map.entry(id).and_modify(|e| *e += 1).or_insert(0);
    }

    let mut result = 1;

    for _i in 0..3 {
        let max_key_value = map
            .iter()
            .min_by_key(|&(_, v)| v)
            .expect("Expected max value exists");

        let max_key = *max_key_value.0;

        map.remove_entry(&max_key);
        result *= max_key;
    }

    Some(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file_input(
            "examples",
            DAY,
            "example_1.txt",
        ));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file_input(
            "examples",
            DAY,
            "example_1.txt",
        ));
        assert_eq!(result, Some(193050));
    }
}
