advent_of_code::solution!(8);

pub fn part_one(input: &str) -> Option<String> {
    solve(input, false)
}

pub fn part_two(input: &str) -> Option<String> {
    solve(input, true)
}

fn solve(input: &str, part_2: bool) -> Option<String> {
    let mut lines = input.trim_end().lines();
    let seed = lines
        .next()
        .expect("Expected Line!")
        .split_once("Seed: ")
        .expect("Expected seed!")
        .1;
    let mut start: u64 = lines
        .next()
        .expect("Expected Line!")
        .split_once("Password start: ")
        .expect("Expected start!")
        .1
        .parse::<u64>()
        .expect("Expected uint")
        - 1;
    if part_2 {
        start += 100000000000000;
    }
    let length: u64 = lines
        .next()
        .expect("Expected Line!")
        .split_once("Password length: ")
        .expect("Expected length!")
        .1
        .parse()
        .expect("Expected uint");

    // len(0) = len(seed)
    // len(L) =  len(L-1) + L
    //
    // pos
    // 1 - get iteration for position
    // 2 - reverse position until iteration 0
    // 3 - return seed[rev pos]
    //
    // Get_pos
    // pos, iteration L
    // get relative pos in iteration
    // prev pos = Get_pos(L-1 + (L-1 - relative_pos))

    // Don't need this for the fast version!
    //let iteration_lengths = pre_compute_iterations(seed.len() as u64, start + length);

    let mut result_vec = Vec::new();
    for i in 0..length {
        let pos = start + i;
        let result_pos = get_initial_pos_fast(pos, seed.len() as u64);
        let result_seed_char = seed.chars().collect::<Vec<char>>()[result_pos as usize];
        result_vec.push(result_seed_char);
    }

    let result: String = result_vec.into_iter().collect();

    Some(result)
}

fn get_initial_pos_fast(mut pos: u64, seed_len: u64) -> u64 {
    while pos >= seed_len {
        let iteration = get_iteration_for_position_fast(pos, seed_len);
        let iteration_start = seed_len + (iteration * (iteration - 1)) / 2;
        let relative_pos_in_iteration = pos - iteration_start;

        pos = (2 * iteration - 2) - relative_pos_in_iteration;
    }
    pos
}

fn get_iteration_for_position_fast(pos: u64, seed_len: u64) -> u64 {
    // Iteration for k ≥ 1 starts at seed_len + k(k-1)/2)
    // So seed_len +  k(k-1)/2) <= pos
    // We can solve the quadratic equation for k here.
    // k^2 - k  - 2*(pos - seed_len) = 0;
    // k = 1 + sqrt[ 1 + (4 * 1 * 2 * (pos - seed_len)) ] / 2

    if pos < seed_len {
        return 0;
    }
    let offset = pos - seed_len;
    1 + (((1 + 8 * offset).isqrt() - 1) / 2)
}

// // Still working fine, but we can do better (TM)
// // Restores initial seed position
// fn get_initial_pos(pos: u64, iteration_lengths: &[u64]) -> u64 {
//     let iteration = get_iteration_for_position(pos, iteration_lengths);
//     if iteration == 0 {
//         return pos;
//     }
//     let iteration_start = iteration_lengths[iteration as usize];
//     let relative_pos_in_iteration = pos - iteration_start;

//     // index by-one magic
//     let prev_pos = (2 * iteration - 2) - relative_pos_in_iteration;
//     get_initial_pos(prev_pos, iteration_lengths)
// }

// fn get_iteration_for_position(pos: u64, iteration_lengths: &[u64]) -> u64 {
//     iteration_lengths
//         .iter()
//         .enumerate()
//         .find(|(_iteration, value)| **value > pos)
//         .expect("Expected existing iteration")
//         .0 as u64
//         - 1
// }

// // Returns the vector of start iterations positions
// fn pre_compute_iterations(seed_len: u64, max_pos: u64) -> Vec<u64> {
//     let mut result = Vec::new();
//     let mut current_pos = seed_len;
//     let mut current_iteration = 1;
//     result.push(0);

//     while current_pos <= max_pos {
//         result.push(current_pos);
//         current_pos += current_iteration;
//         current_iteration += 1;
//     }

//     result.push(current_pos);

//     result
//}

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
        assert_eq!(result, Some("dceacbed".to_string()));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file_input(
            "examples",
            DAY,
            "example_1.txt",
        ));
        assert_eq!(result, Some("edebcaac".to_string()));
    }
}
