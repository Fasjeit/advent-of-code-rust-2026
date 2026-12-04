use std::vec;

advent_of_code::solution!(4);

pub fn part_one(input: &str) -> Option<u64> {
    let codes = input.trim_end().lines();
    let mut res = 0;
    for code in codes {
        //res += find_matching_seq(code);
        res += fold_pattern(code);
    }
    Some(res)
}

pub fn part_two(input: &str) -> Option<u64> {
    let code = input.replace(['\n', '\r'], "");
    //let result = find_matching_seq(&code);
    let result = fold_pattern(&code);
    Some(result)
}

fn fold_pattern(pattern: &str) -> u64 {
    let pattern_chars: Vec<char> = pattern.chars().collect();
    'fold: for fold_len in 1..(pattern.len() + 1) {
        let mut folded_pattern = vec!['?'; fold_len];
        #[allow(clippy::needless_range_loop)]
        for index in 0..fold_len {
            // check index == index + (fold_len)*k in folded_pattern
            // index + (fold_len)*k = pos
            for pos in (index..pattern_chars.len()).step_by(fold_len) {
                if pattern_chars[pos] != '?' {
                    if folded_pattern[index] == '?' {
                        // update the pattern
                        folded_pattern[index] = pattern_chars[pos];
                    } else if folded_pattern[index] != pattern_chars[pos] {
                        // chars mismatch - try next pattern
                        continue 'fold;
                    }
                }
            }
        }
        //println!("folding pattern found! {:?}", folded_pattern);
        return folded_pattern.len() as u64;
    }

    panic!("Cannot fold pattern {pattern}");
}

// fn find_matching_seq(pattern: &str) -> u64 {
//     // too slow :(
//     let pattern_chars = ['r', 'o', 'y', 'g', 'b', 'v'];
//     let seq_max_len = pattern.len();

//     // max len buffer
//     let mut seq = vec!['r'; seq_max_len];

//     for len in 1..(seq_max_len + 1) {
//         println!("testing len = [{len}]");
//         let seq_max_id = 6_u64.pow(len as u32);

//         for id in 0..seq_max_id {
//             // reset part of the buffer
//             let current_seq = &mut seq[..len];
//             current_seq.fill('r');

//             let mut id_c = id;
//             let mut index = 0;
//             while id_c > 0 {
//                 current_seq[index] = pattern_chars[id_c as usize % 6];
//                 id_c /= 6;
//                 index += 1;
//             }
//             let pattern_string: String = current_seq.iter().collect();
//             if match_pattern(&pattern_string, pattern) {
//                 //println!("match! {:?}", current_seq);
//                 return pattern_string.len() as u64;
//             }
//         }
//     }

//     panic!("No pattern found for {pattern}")
// }

// fn match_pattern(seq: &str, pattern: &str) -> bool {
//     let seq_chars: Vec<char> = seq.chars().collect();
//     for (i, p) in pattern.chars().enumerate() {
//         if p == '?' || seq_chars[i % seq.len()] == p {
//             continue;
//         }
//         return false;
//     }

//     true
// }

#[cfg(test)]
mod tests {
    use super::*;

    // #[test]
    // fn test_pattern_match_t() {
    //     let result = match_pattern("ovyvo", "o??v???y");
    //     assert_eq!(result, true);
    // }

    // #[test]
    // fn test_pattern_match_f() {
    //     let result = match_pattern("ovrvo", "o??v???y");
    //     assert_eq!(result, false);
    // }

    #[test]
    fn test_pattern_fold_1() {
        let result = fold_pattern("rgbrgbrgbr");
        assert_eq!(result, 3);
    }

    #[test]
    fn test_pattern_fold_2() {
        let result = fold_pattern("?rv");
        assert_eq!(result, 2);
    }

    #[test]
    fn test_pattern_fold_3() {
        let result = fold_pattern("o??v???y");
        assert_eq!(result, 5);
    }

    #[test]
    fn test_pattern_fold_4() {
        let result = fold_pattern("??bg?v??");
        assert_eq!(result, 4);
    }

    #[test]
    fn test_pattern_fold_5() {
        let result = fold_pattern("??b?????");
        assert_eq!(result, 1);
    }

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
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file_input(
            "examples",
            DAY,
            "example_2.txt",
        ));
        assert_eq!(result, Some(16));
    }
}
