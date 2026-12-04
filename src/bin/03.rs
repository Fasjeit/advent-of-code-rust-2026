use std::{cmp::max, cmp::min, fmt::Display};

use advent_of_code::advent_stdlib::{Index, Matrix};

advent_of_code::solution!(3);

pub fn part_one(input: &str) -> Option<u64> {
    let map = Matrix::<MapCell>::from_char_input(input.trim_end());
    let min_map_dim = min(map.size.x, map.size.y);

    let mut result = 0;
    for x in 0..min(min_map_dim, map.size.x) {
        for y in 0..min(min_map_dim, map.size.y) {
            result += detect_square_for_index(Index { x, y }, &map);
        }
    }

    Some(result)
}

pub fn part_two(input: &str) -> Option<u64> {
    let map = Matrix::<MapCell>::from_char_input(input.trim_end());
    let min_map_dim = min(map.size.x, map.size.y);

    let mut result = 0;
    for x in 0..min(min_map_dim, map.size.x) {
        for y in 0..min(min_map_dim, map.size.y) {
            result += detect_rotating_square_for_index(Index { x, y }, &map);
        }
    }

    Some(result)
}

fn detect_square_for_index(index: Index, map: &Matrix<MapCell>) -> u64 {
    // Check trees as square corners with increasing size
    if !map[index].has_tree {
        return 0;
    }

    // maximum possible square still fit in the map in current index
    let max_len = min(map.size.x, map.size.y) - max(index.x, index.y);
    let mut result = 0;

    for len in 1..max_len {
        if map[index.y][index.x + len].has_tree
            && map[index.y + len][index.x].has_tree
            && map[index.y + len][index.x + len].has_tree
        {
            result += 1;
        }
    }

    result
}

fn detect_rotating_square_for_index(index: Index, map: &Matrix<MapCell>) -> u64 {
    // Check trees as square corners with increasing size and rots

    // maximum possible square still fit in the map in current index
    let max_len = min(map.size.x, map.size.y) - max(index.x, index.y);
    let mut result = 0;
    // possible rotations are size of len-1
    // to rotate
    // # . . #     . # . .
    // . . . .     . . . #
    // . . . .     # . . .
    // # . . #     . . # .
    // x + rot
    // y + rot
    // x - rot
    // y - rot

    // . . 1 . . . .   1 = (2,0)
    // . . . . 2 . .   2 = (4,1)
    // . 3 . . . . 4   3 = (1,2), 4 = (6,2)
    // . . . 5 . . .   5 = (3,3)
    // 6 . . . . 7 .   6 = (0,4), 7 = (5,4)
    // . . 8 . . . .   8 = (2,5)
    // . . . . 9 . .   9 = (4,6)
    // medium
    // rot 3
    // len 4
    // start pos (3,1)

    for len in 1..max_len {
        for rot in 0..len {
            // if len == 4 && rot == 3 && index == (Index { x: 3, y: 1 }) {
            //     dbg!("here!");
            // }
            if map[index.y][index.x + rot].has_tree
                && map[index.y + rot][index.x + len].has_tree
                && map[index.y + len][index.x + len - rot].has_tree
                && map[index.y + len - rot][index.x].has_tree
            {
                // println!(
                //     "({},{})-({},{})-({},{})-({},{})={}={}",
                //     index.x + rot,
                //     index.y,
                //     index.x + len,
                //     index.y + rot,
                //     index.x + len - rot,
                //     index.y + len,
                //     index.x,
                //     index.y + len - rot,
                //     len,
                //     rot
                // );
                result += 1;
            }
        }
    }

    result
}

pub struct MapCell {
    pub has_tree: bool,
}

impl MapCell {
    pub fn new(has_tree: bool) -> Self {
        MapCell { has_tree }
    }
}

impl From<char> for MapCell {
    fn from(value: char) -> Self {
        match value {
            '.' => MapCell::new(false),
            '#' => MapCell::new(true),
            _ => panic!("Unknown char in map data!"),
        }
    }
}

impl Display for MapCell {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut ch = '.';
        if self.has_tree {
            ch = '#'
        }
        write!(f, "{}", ch)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one_1() {
        let result = part_one(&advent_of_code::template::read_file_input(
            "examples",
            DAY,
            "example_1.txt",
        ));
        assert_eq!(result, Some(1));
    }

    #[test]
    fn test_part_one_2() {
        let result = part_one(&advent_of_code::template::read_file_input(
            "examples",
            DAY,
            "example_2.txt",
        ));
        assert_eq!(result, Some(1));
    }

    #[test]
    fn test_part_one_3() {
        let result = part_one(&advent_of_code::template::read_file_input(
            "examples",
            DAY,
            "example_3.txt",
        ));
        assert_eq!(result, Some(1));
    }

    #[test]
    fn test_part_one_4() {
        let result = part_one(&advent_of_code::template::read_file_input(
            "examples",
            DAY,
            "example_4.txt",
        ));
        assert_eq!(result, Some(1));
    }

    #[test]
    fn test_part_one_5() {
        let result = part_one(&advent_of_code::template::read_file_input(
            "examples",
            DAY,
            "example_5.txt",
        ));
        assert_eq!(result, Some(2));
    }

    #[test]
    fn test_part_one_6() {
        let result = part_one(&advent_of_code::template::read_file_input(
            "examples",
            DAY,
            "example_6.txt",
        ));
        assert_eq!(result, Some(2));
    }

    #[test]
    fn test_part_one_7() {
        let result = part_one(&advent_of_code::template::read_file_input(
            "examples",
            DAY,
            "example_7.txt",
        ));
        assert_eq!(result, Some(2));
    }

    #[test]
    fn test_part_one_8() {
        let result = part_one(&advent_of_code::template::read_file_input(
            "examples",
            DAY,
            "example_8.txt",
        ));
        assert_eq!(result, Some(2));
    }

    #[test]
    fn test_part_one_9() {
        let result = part_one(&advent_of_code::template::read_file_input(
            "examples",
            DAY,
            "example_9.txt",
        ));
        assert_eq!(result, Some(5));
    }

    #[test]
    fn test_part_one_10() {
        let result = part_one(&advent_of_code::template::read_file_input(
            "examples",
            DAY,
            "example_10.txt",
        ));
        assert_eq!(result, Some(30));
    }

    #[test]
    fn test_part_two_1() {
        let result = part_two(&advent_of_code::template::read_file_input(
            "examples",
            DAY,
            "example_2_1.txt",
        ));
        assert_eq!(result, Some(1));
    }

    #[test]
    fn test_part_two_2() {
        let result = part_two(&advent_of_code::template::read_file_input(
            "examples",
            DAY,
            "example_2_2.txt",
        ));
        assert_eq!(result, Some(1));
    }

    #[test]
    fn test_part_two_3() {
        let result = part_two(&advent_of_code::template::read_file_input(
            "examples",
            DAY,
            "example_2_3.txt",
        ));
        assert_eq!(result, Some(1));
    }

    #[test]
    fn test_part_two_4() {
        let result = part_two(&advent_of_code::template::read_file_input(
            "examples",
            DAY,
            "example_2_4.txt",
        ));
        assert_eq!(result, Some(1));
    }

    #[test]
    fn test_part_two_5() {
        let result = part_two(&advent_of_code::template::read_file_input(
            "examples",
            DAY,
            "example_2_5.txt",
        ));
        assert_eq!(result, Some(6));
    }

    #[test]
    fn test_part_two_6() {
        let result = part_two(&advent_of_code::template::read_file_input(
            "examples",
            DAY,
            "example_2_6.txt",
        ));
        assert_eq!(result, Some(6));
    }

    #[test]
    fn test_part_two_7() {
        let result = part_two(&advent_of_code::template::read_file_input(
            "examples",
            DAY,
            "example_2_7.txt",
        ));
        assert_eq!(result, Some(5));
    }

    #[test]
    fn test_part_two_8() {
        let result = part_two(&advent_of_code::template::read_file_input(
            "examples",
            DAY,
            "example_2_8.txt",
        ));
        assert_eq!(result, Some(196));
    }
}
