use std::collections::HashMap;

advent_of_code::solution!(2);

pub fn part_one(input: &str) -> Option<u64> {
    let requested_states = input.trim_end().chars().map(|c| match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("Unexpected char"),
    });

    let mut current_state: i64 = 0;
    let mut distance: i64 = 0;

    for requested_state in requested_states {
        distance += if requested_state == current_state {
            6
        } else {
            (requested_state - current_state).rem_euclid(6)
        };
        current_state = requested_state;
    }

    Some(distance as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    let requested_states = input.trim_end().chars().map(|c| match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("Unexpected char"),
    });

    let mut count = HashMap::new();
    for state in requested_states {
        count.entry(state).and_modify(|e| *e += 1).or_insert(1);
    }

    // sorted order is r(0) - v(5) - ... - o(1)
    // each state change should be done correctly
    // changing to the same state give 6 to distance
    let order: Vec<i64> = vec![0, 5, 4, 3, 2, 1];

    let mut current_state: i64 = 0;
    let mut distance: i64 = 0;

    for state in order {
        if count.contains_key(&state) && count[&state] > 0 {
            let transition_cost = if state == current_state {
                6 // only for initial state
            } else {
                (state - current_state).rem_euclid(6)
            };

            let staying_cost = (count[&state] - 1) * 6;

            distance += transition_cost + staying_cost;

            current_state = state;
        }
    }

    Some(distance as u64)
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
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two_1() {
        let result = part_two(&advent_of_code::template::read_file_input(
            "examples",
            DAY,
            "example_2.txt",
        ));
        assert_eq!(result, Some(32));
    }

    #[test]
    fn test_part_two_2() {
        let result = part_two(&advent_of_code::template::read_file_input(
            "examples",
            DAY,
            "example_3.txt",
        ));
        assert_eq!(result, Some(33));
    }

    #[test]
    fn test_part_two_3() {
        let result = part_two(&advent_of_code::template::read_file_input(
            "examples",
            DAY,
            "example_4.txt",
        ));
        assert_eq!(result, Some(55));
    }

    #[test]
    fn test_part_two_4() {
        let result = part_two(&advent_of_code::template::read_file_input(
            "examples",
            DAY,
            "example_5.txt",
        ));
        assert_eq!(result, Some(103));
    }
}
