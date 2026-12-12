use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, VecDeque},
    fmt::Display,
};

use advent_of_code::advent_stdlib::{Direction, Index, Matrix};

advent_of_code::solution!(12, 1);

pub fn part_one(input: &str) -> Option<u64> {
    solve_for_expansions(input, 8)
}

pub fn solve_for_expansions(input: &str, expansions: usize) -> Option<u64> {
    // https://www.reddit.com/r/adventofcode/s/saxDf7W4gc
    // "Hoped and prayed that only having to consider the center door would be good enough. It was!"
    // Collapse mundane rooms into from-to costs for each door
    // Collapse each map recursively, the path goes through central doors only, so safe to collapse
    // only to one (central) door.
    // Run dijkstra on collapsed map after all recursion maps collapsed.
    // Expansion 0 is initial T expansion, so we need to expand 'expansions+1' times
    // Store only one recursive map for each named room, updating it each recursion level
    // based on recursion maps of all rooms from previous iteration.

    let rooms = parse_input(input);

    // Collapse mundane (expansion 0)
    let mut current_level: HashMap<char, CollapsedMap> = rooms
        .iter()
        .map(|(&name, room)| (name, collapse_mundane(room)))
        .collect();

    // Collapse current_level (expansions [0, expansions])
    for _ in 0..=expansions {
        current_level = rooms
            .iter()
            .map(|(&name, room)| (name, collapse_recursive(room, &current_level)))
            .collect();
    }

    // Find path in T room
    current_level[&'T']
        .costs
        .get(&(Direction::Left, Direction::Right))
        .copied()
}

fn dijkstra_recursive(
    room: &Room,
    prev_level: &HashMap<char, CollapsedMap>,
    starts: &[(Index, Direction)],
) -> HashMap<(Index, Direction), u64> {
    let mut destination_costs: HashMap<(Index, Direction), u64> = HashMap::new();
    let mut heap = BinaryHeap::new();

    for &start in starts {
        destination_costs.insert(start, 0);
        heap.push(Reverse((0_u64, start)));
    }

    // State is cost - standing in cell index = ind; at the entrance dir.
    // Possible actions:
    // 1 - Go from one direction to another inside the room
    // 2 - Go to the neighbor room

    while let Some(Reverse((cost, (ind, from_dir)))) = heap.pop() {
        if cost > *destination_costs.get(&(ind, from_dir)).unwrap_or(&u64::MAX) {
            continue;
        }

        // 1. Move from from_dir to next_dir for each next_dir getting the costs from room_traversal_cost
        let current_room_name = room.recursive_grid[ind].char;
        let current_room_collapsed = &prev_level[&current_room_name];

        for next_dir in [
            Direction::Up,
            Direction::Down,
            Direction::Left,
            Direction::Right,
        ] {
            if let Some(&room_traversal_cost) =
                current_room_collapsed.costs.get(&(from_dir, next_dir))
            {
                let next_cost = cost + room_traversal_cost;
                let next_state = (ind, next_dir);
                if next_cost < *destination_costs.get(&next_state).unwrap_or(&u64::MAX) {
                    destination_costs.insert(next_state, next_cost);
                    heap.push(Reverse((next_cost, next_state)));
                }
            }
        }

        // 2. Move to the neighbor room
        if let Some(next_idx) = ind.navigate_to(&room.recursive_grid, &from_dir) {
            // Coming from the right we ending up in the left.
            let neighbor_state = (next_idx, from_dir.reverse());
            let new_cost = cost + 1;
            if new_cost < *destination_costs.get(&neighbor_state).unwrap_or(&u64::MAX) {
                destination_costs.insert(neighbor_state, new_cost);
                heap.push(Reverse((new_cost, neighbor_state)));
            }
        }
    }

    destination_costs
}

fn collapse_recursive(room: &Room, prev_level: &HashMap<char, CollapsedMap>) -> CollapsedMap {
    let doors = &prev_level[&room.name].doors;
    let max_x = room.recursive_grid.size.x - 1;
    let max_y = room.recursive_grid.size.y - 1;

    let outer_ports = HashMap::from([
        (
            Direction::Up,
            (
                Index {
                    x: doors[&Direction::Up].x,
                    y: 0,
                },
                Direction::Up,
            ),
        ),
        (
            Direction::Down,
            (
                Index {
                    x: doors[&Direction::Down].x,
                    y: max_y,
                },
                Direction::Down,
            ),
        ),
        (
            Direction::Left,
            (
                Index {
                    x: 0,
                    y: doors[&Direction::Left].y,
                },
                Direction::Left,
            ),
        ),
        (
            Direction::Right,
            (
                Index {
                    x: max_x,
                    y: doors[&Direction::Right].y,
                },
                Direction::Right,
            ),
        ),
    ]);

    let mut costs = HashMap::new();

    for (&from_dir, &start_port) in &outer_ports {
        let dirs = dijkstra_recursive(room, prev_level, &[start_port]);

        for (&to_dir, &end_port) in &outer_ports {
            if let Some(&d) = dirs.get(&end_port) {
                costs.insert((from_dir, to_dir), d);
            }
        }
    }

    CollapsedMap {
        costs,
        doors: doors.clone(),
    }
}

fn bfs_mundane(grid: &mut Matrix<MundaneMapCell>, start: Index) {
    let mut queue = VecDeque::new();
    grid[start].cost = 0;
    queue.push_back(start);

    while let Some(idx) = queue.pop_front() {
        let next_cost = grid[idx].cost + 1;

        for dir in [
            Direction::Up,
            Direction::Down,
            Direction::Left,
            Direction::Right,
        ] {
            if let Some(next_idx) = idx.navigate_to(grid, &dir)
                && !grid[next_idx].has_wall()
                && grid[next_idx].cost == u64::MAX
            {
                grid[next_idx].cost = next_cost;
                queue.push_back(next_idx);
            }
        }
    }
}

fn collapse_mundane(room: &Room) -> CollapsedMap {
    let doors = find_doors(&room.mundane_grid);
    let mut costs = HashMap::new();

    for (&from_dir, &start_idx) in &doors {
        let mut grid = room.mundane_grid.clone();
        bfs_mundane(&mut grid, start_idx);

        for (&to_dir, &end_idx) in &doors {
            let cost = grid[end_idx].cost;
            if cost != u64::MAX {
                costs.insert((from_dir, to_dir), cost);
            }
        }
    }

    CollapsedMap { costs, doors }
}

fn find_doors(grid: &Matrix<MundaneMapCell>) -> HashMap<Direction, Index> {
    let mut doors = HashMap::new();
    let max_x = grid.size.x - 1;
    let max_y = grid.size.y - 1;

    for x in 0..grid.size.x {
        if !grid[Index { x, y: 0 }].has_wall() {
            doors.insert(Direction::Up, Index { x, y: 0 });
        }
        if !grid[Index { x, y: max_y }].has_wall() {
            doors.insert(Direction::Down, Index { x, y: max_y });
        }
    }

    for y in 0..grid.size.y {
        if !grid[Index { x: 0, y }].has_wall() {
            doors.insert(Direction::Left, Index { x: 0, y });
        }
        if !grid[Index { x: max_x, y }].has_wall() {
            doors.insert(Direction::Right, Index { x: max_x, y });
        }
    }

    if doors.len() != 4 {
        panic!("Expected exactly 4 doors on outer walls");
    }

    doors
}

fn parse_input(input: &str) -> HashMap<char, Room> {
    let blocks: Vec<&str> = input.trim_end().split("\n\n").collect();
    let mut rooms = HashMap::new();

    for chunk in blocks.as_chunks::<3>().0 {
        let name = chunk[0]
            .trim()
            .strip_prefix("Room \"")
            .and_then(|s| s.chars().next())
            .expect("Invalid room header format");

        let recursive_grid = Matrix::from_char_input(chunk[1].trim());
        let mundane_grid = Matrix::from_char_input(chunk[2].trim());

        rooms.insert(
            name,
            Room {
                name,
                recursive_grid,
                mundane_grid,
            },
        );
    }

    rooms
}

#[derive(Debug, Clone)]
struct Room {
    pub name: char,
    pub recursive_grid: Matrix<RecursiveMapCell>,
    pub mundane_grid: Matrix<MundaneMapCell>,
}

struct CollapsedMap {
    costs: HashMap<(Direction, Direction), u64>,
    doors: HashMap<Direction, Index>,
}

#[derive(Debug, Clone)]
struct RecursiveMapCell {
    pub char: char,
}

#[derive(Debug, Clone)]
struct MundaneMapCell {
    pub has_wall: bool,
    pub cost: u64,
}

impl MundaneMapCell {
    pub fn new(has_wall: bool) -> Self {
        MundaneMapCell {
            has_wall,
            cost: u64::MAX,
        }
    }

    pub fn has_wall(&self) -> bool {
        self.has_wall
    }
}

impl From<char> for RecursiveMapCell {
    fn from(value: char) -> Self {
        RecursiveMapCell { char: value }
    }
}

impl Display for RecursiveMapCell {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let ch = self.char;
        write!(f, "{}", ch)
    }
}

impl From<char> for MundaneMapCell {
    fn from(value: char) -> Self {
        match value {
            '.' => MundaneMapCell::new(false),
            '#' => MundaneMapCell::new(true),
            _ => panic!("Unknown char in map data!"),
        }
    }
}

impl Display for MundaneMapCell {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut ch = '.';
        if self.has_wall() {
            ch = '#'
        } else if self.cost < 10 {
            ch = self.cost.to_string().chars().collect::<Vec<char>>()[0]
        }
        write!(f, "{}", ch)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one_1_rec() {
        let result = solve_for_expansions(
            &advent_of_code::template::read_file_input("examples", DAY, "example_1.txt"),
            0,
        );
        assert_eq!(result, Some(40));
    }

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file_input(
            "examples",
            DAY,
            "example_1.txt",
        ));
        assert_eq!(result, Some(19472200));
    }
}
