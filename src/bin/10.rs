use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, VecDeque},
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
    let mut result = 1;
    for block in input.trim().split("\n\n") {
        result *= solve_broadcast_astar(block).unwrap();
    }

    Some(result)
}

fn solve_broadcast_astar(input: &str) -> Option<u64> {
    let map = Matrix::<MapCell>::from_char_input(input.trim_end());

    // Pre-compute all shortest path (to nearest shelter) cost for all cells
    let mut dist_to_shelter_pre_compute = HashMap::new();
    let mut bfs_to_visit = VecDeque::new();

    for index in map.enumerate_indexes(false) {
        if map[index].shelter {
            dist_to_shelter_pre_compute.insert(index, 0u64);
            bfs_to_visit.push_back(index);
        }
    }

    while let Some(cur) = bfs_to_visit.pop_front() {
        let next_d = dist_to_shelter_pre_compute[&cur] + 1;
        for dir in [
            Direction::Up,
            Direction::Down,
            Direction::Left,
            Direction::Right,
        ] {
            if let Some(next) = cur.navigate_to(&map, &dir)
                && !map[next].has_wall()
                && !dist_to_shelter_pre_compute.contains_key(&next)
            {
                dist_to_shelter_pre_compute.insert(next, next_d);
                bfs_to_visit.push_back(next);
            }
        }
    }

    let initial_robots: Vec<Index> = map
        .enumerate_indexes(false)
        .into_iter()
        .filter(|&idx| map[idx].robot)
        .collect();

    // A* heuristic: we need at least as many steps as the farthest robot needs
    // heuristic robot_pos -> cost for the farthest robot:
    let heuristic = |robots_pos: &[Index]| -> Option<u64> {
        robots_pos
            .iter()
            .map(|pos| dist_to_shelter_pre_compute.get(pos).copied())
            .max()
            .flatten()
    };

    let initial_heuristic = heuristic(&initial_robots)?;

    // Discovered, but not visited set
    // heuristic - cost - robots_pos
    let mut to_visit_set = BinaryHeap::new();

    // Best discovered cost fot position
    let mut best_costs: HashMap<Vec<Index>, u64> = HashMap::new();

    best_costs.insert(initial_robots.clone(), 0);
    to_visit_set.push(Reverse((initial_heuristic, 0u64, initial_robots)));

    // A*
    while let Some(Reverse((_f, cost, robots))) = to_visit_set.pop() {
        // All robots in shelters?
        if robots.iter().all(|&pos| map[pos].shelter) {
            return Some(cost);
        }

        if best_costs
            .get(&robots)
            .is_some_and(|&prev_cost| cost > prev_cost)
        {
            continue;
        }

        let next_cost = cost + 1;

        for dir in [
            Direction::Up,
            Direction::Down,
            Direction::Left,
            Direction::Right,
        ] {
            // Move each robot independently (as all are isolated)
            let next_robots: Vec<Index> = robots
                .iter()
                .map(|&pos| match pos.navigate_to(&map, &dir) {
                    Some(next) if !map[next].has_wall() => next,
                    _ => pos,
                })
                .collect();

            if let Some(heuristic) = heuristic(&next_robots)
                && best_costs
                    .get(&next_robots)
                    .is_none_or(|&prev_cost| next_cost < prev_cost)
            {
                // Insert will override if needed
                best_costs.insert(next_robots.clone(), next_cost);
                to_visit_set.push(Reverse((next_cost + heuristic, next_cost, next_robots)));
            }
        }
    }

    None
}

fn find_cost_for_map(input: &str) -> Option<u64> {
    // It turns out there is no robot blocking here :(
    // So the code is much simple then initial one

    let map = Matrix::<MapCell>::from_char_input(input.trim_end());
    let mut total_cost = 0;

    for index in map.enumerate_indexes(false) {
        if map[index].robot {
            let cost = find_closest_shelter(&map, index)?;
            total_cost += cost;
        }
    }

    Some(total_cost)
}

fn find_closest_shelter(matrix: &Matrix<MapCell>, start_position: Index) -> Option<u64> {
    // Returns cost BFS style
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
            return Some(cost);
        }

        let next_cost = cost + 1;

        let mut next_positions = vec![];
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

        for dir in [
            Direction::Up,
            Direction::Down,
            Direction::Left,
            Direction::Right,
        ] {
            if let Some(next_index) = index.navigate_to(matrix, &dir)
             && !matrix[next_index].has_wall()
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
}

impl MapCell {
    pub fn new(has_crystal: bool) -> Self {
        MapCell {
            has_crystal,
            robot: false,
            shelter: false,
        }
    }

    pub fn new_robot() -> Self {
        MapCell {
            has_crystal: false,
            robot: true,
            shelter: false,
        }
    }

    pub fn new_shelter() -> Self {
        MapCell {
            has_crystal: false,
            robot: false,
            shelter: true,
        }
    }

    pub fn has_wall(&self) -> bool {
        self.has_crystal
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
    fn test_part_two_1() {
        let result = part_two(&advent_of_code::template::read_file_input(
            "examples",
            DAY,
            "example_1.txt",
        ));
        assert_eq!(result, Some(21));
    }

    #[test]
    fn test_part_two_2() {
        let result = part_two(&advent_of_code::template::read_file_input(
            "examples",
            DAY,
            "example_2.txt",
        ));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two_3() {
        let result = part_two(&advent_of_code::template::read_file_input(
            "examples",
            DAY,
            "example_3.txt",
        ));
        assert_eq!(result, Some(34));
    }
}
