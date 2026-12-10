use std::{
    cmp::Reverse,
    collections::{BTreeSet, BinaryHeap, HashMap, HashSet},
    fmt::Display,
};

use advent_of_code::advent_stdlib::{Direction, Index, Matrix};

advent_of_code::solution!(10);

pub fn part_one(input: &str) -> Option<u64> {
    let mut result = 1;
    for block in input.trim().split("\n\n") {
        result *= find_cost_for_map(block).unwrap();
    }

    Some(result)
}

pub fn part_two(input: &str) -> Option<u64> {
    None
}

fn find_cost_for_map(input: &str) -> Option<u64> {
    // For all robots find a robot to closest shelter and its path
    // follow the path backwards for blocking at the COST iteration
    // redo step 1 until no more robots.

    let mut map = Matrix::<MapCell>::from_char_input(input.trim_end());
    let mut robots_starting_pos: Vec<Index> = Vec::new();
    for index in map.enumerate_indexes(false) {
        if map[index].robot {
            robots_starting_pos.push(index);
        }
    }

    let mut total_cost = 0;

    while !robots_starting_pos.is_empty() {
        // End shelter pos - cost - path
        let mut best_run: Option<(usize, u64, Vec<(u64, Index)>)> = None;

        // Find the robot with the shortest path to its closest shelter
        for (vec_idx, &robot_pos) in robots_starting_pos.iter().enumerate() {
            if let Some((cost, path)) = find_closest_shelter(&map, robot_pos) {
                if let Some((_, best_cost, _)) = &best_run {
                    if cost < *best_cost {
                        best_run = Some((vec_idx, cost, path));
                    }
                } else {
                    // don't have any
                    best_run = Some((vec_idx, cost, path));
                }
            }
        }

        match best_run {
            Some((vec_idx, cost, path)) => {
                total_cost += cost;

                // Follow the path backwards and block cells at their respective timestamps
                for (time, pos) in path.into_iter().rev() {
                    map[pos].blocked_at.insert(time);
                }

                let start_pos = robots_starting_pos.remove(vec_idx);
                //map[start_pos].robot = false;
            }
            None => {
                // Some robots cannot reach any shelter.
                return None;
            }
        }
    }

    //map.print_tabbed();

    Some(total_cost)
}

fn find_closest_shelter(
    matrix: &Matrix<MapCell>,
    start_position: Index,
) -> Option<(u64, Vec<(u64, Index)>)> {
    // Returns cost - path
    // The path is indexes and costs for a path all along
    // Cost is also the time the cell is blocked by this robot
    let mut safe_counter = 1_000_000;

    // The set of next states
    let mut to_visit_set = BinaryHeap::<Reverse<(u64, Index)>>::new();

    // Linked links of path cells, 'state <- comes from state' to rebuild the path
    let mut came_from = HashMap::<(u64, Index), (u64, Index)>::new();

    // (cost, recursion_level, position)
    to_visit_set.push(Reverse((0, start_position)));

    while let Some(Reverse((cost, index))) = to_visit_set.pop() {
        if safe_counter <= 0 {
            panic!("Safe counter stop.");
        }
        safe_counter -= 1;

        // stop as soon as we reach the first shelter
        if matrix[index].shelter {
            // Rebuild the path to it
            let mut path = vec![(cost, index)];
            let mut cur = (cost, index);
            while let Some(&prev) = came_from.get(&cur) {
                path.push(prev);
                cur = prev;
            }
            path.reverse();
            return Some((cost, path));
        }

        let next_cost = cost + 1;

        // generate possible next positions including waiting in place
        let mut next_positions = vec![index];
        for dir in [
            Direction::Up,
            Direction::Down,
            Direction::Left,
            Direction::Right,
        ] {
            if let Some(next_index) = index.navigate_to(matrix, &dir) {
                next_positions.push(next_index);
            }
        }

        for next_index in next_positions {
            if !matrix[next_index].has_wall(next_cost) // not blocked
                && !came_from.contains_key(&(next_cost, next_index)) // not the direction we came from
                && (next_cost, next_index) != (0, start_position)
            {
                came_from.insert((next_cost, next_index), (cost, index));
                to_visit_set.push(Reverse((next_cost, next_index)));
            }
        }
    }

    None
}

#[derive(Debug, Clone)]
pub struct MapCell {
    pub has_crystal: bool,
    pub robot: bool,
    pub shelter: bool,
    pub blocked_at: BTreeSet<u64>, // BTreeSet for sorted display only
}

impl MapCell {
    pub fn new(has_crystal: bool) -> Self {
        MapCell {
            has_crystal,
            robot: false,
            shelter: false,
            blocked_at: BTreeSet::new(),
        }
    }

    pub fn new_robot() -> Self {
        MapCell {
            has_crystal: false,
            robot: true,
            shelter: false,
            blocked_at: BTreeSet::from([0]),
        }
    }

    pub fn new_shelter() -> Self {
        MapCell {
            has_crystal: false,
            robot: false,
            shelter: true,
            blocked_at: BTreeSet::new(),
        }
    }

    pub fn has_wall(&self, time: u64) -> bool {
        self.has_crystal || self.blocked_at.contains(&time)
    }
}

impl From<char> for MapCell {
    fn from(value: char) -> Self {
        match value {
            '.' => MapCell::new(false),
            '#' => MapCell::new(true),
            'S' => MapCell::new_shelter(),
            '@' => MapCell::new_robot(),
            _ => panic!("Unknown char in map data!"),
        }
    }
}

impl Display for MapCell {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut ch = '.';
        if self.has_crystal {
            ch = '#'
        } else if self.shelter {
            ch = 'S'
        } else if self.robot {
            ch = '@'
        } else if !self.blocked_at.is_empty() {
            ch = self
                .blocked_at
                .iter()
                .peekable()
                .peek()
                .unwrap()
                .to_string()
                .chars()
                .collect::<Vec<char>>()[0]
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
        assert_eq!(result, Some(28));
    }

    #[test]
    fn test_part_one_2() {
        let result = part_one(&advent_of_code::template::read_file_input(
            "examples",
            DAY,
            "example_2.txt",
        ));
        assert_eq!(result, Some(36));
    }

    #[test]
    fn test_part_one_3() {
        let result = part_one(&advent_of_code::template::read_file_input(
            "examples",
            DAY,
            "example_3.txt",
        ));
        assert_eq!(result, Some(48));
    }

    #[test]
    fn test_part_one_123() {
        let result = part_one(&advent_of_code::template::read_file_input(
            "examples",
            DAY,
            "example_123.txt",
        ));
        assert_eq!(result, Some(48384));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file_input(
            "examples",
            DAY,
            "example_1.txt",
        ));
        assert_eq!(result, None);
    }
}
