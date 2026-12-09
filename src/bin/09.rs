use std::{collections::HashSet, fmt::Display};

use advent_of_code::advent_stdlib::{Direction, Index, Matrix};

advent_of_code::solution!(9);

pub fn part_one(input: &str) -> Option<u64> {
    // No T connections
    // so each position always has 2 connections.

    let mut map = Matrix::<MapCell>::from_char_input(input);
    //map.print_tabbed();
    //println!();

    loop {
        let mut any_changes = false;
        for y in 0..map.size.y {
            for x in 0..map.size.x {
                if map[y][x].trace == Trace::Damaged
                    && let Some((a, b)) = get_free_connections(Index { x, y }, &map, None)
                {
                    map[y][x].trace = get_trace((a, b));
                    any_changes = true;
                    //map.print_tabbed();
                    //println!();
                }
            }
        }

        if !any_changes {
            break;
        }
    }

    Some(compute_cost(&map))
}

pub fn part_two(input: &str) -> Option<u64> {
    solve_board(input, true)
}

fn compute_cost(map: &Matrix<MapCell>) -> u64 {
    let mut total_cost = 0;

    for index in map.enumerate_indexes(true) {
        let base_time = match map[index].trace {
            Trace::Obstruction | Trace::Damaged => continue,
            Trace::Vertical => 2,
            Trace::Horizontal => 3,
            Trace::LeftUpCorner => 5,     // F
            Trace::RightUpCorner => 7,    // 7
            Trace::LeftDownCorner => 11,  // L
            Trace::RightDownCorner => 13, // J
        };

        let position_factor = 1 + (index.y as u64) + (index.x as u64) * 1000;
        total_cost += base_time * position_factor;
    }

    total_cost
}

fn solve_board(input: &str, single_loop: bool) -> Option<u64> {
    // Solve the circuit board via 'iterative constraint propagation.' (fancy!)
    //
    // Some ideas from https://github.com/tmbarker/advent-of-code/blob/main/Solutions/Y2026/D09/CircuitBoard.cs#
    //
    // 1. **Count remaining damaged cells ('damaged_left'):**
    //    Stop immediately once 'damaged_left == 0'.
    //
    // 2. **Prevent sub-cycles ('single_loop == true' and 'damaged_left > 1'):**
    //    - For each neighbor 'adj' that is a resolved pointing into 'pos', traverse
    //      the traces until reaching the other 'Damaged' cell ('cur').
    //    - If 'cur' is directly adjacent to 'pos' (Manhattan distance == 1), connecting them
    //      would close an isolated loop before the rest of the board is connected. So
    //      adding '(pos, cur)' and '(cur, pos)' to 'banned'.
    //
    // 3. **Resolve forced shapes ('get_free_connections'):**
    //    - Inspect neighbors while skipping obstructions ('#') and 'banned' pairs.
    //    - 'required': adjacent resolved traces already pointing into 'pos'.
    //    - 'possible': 'required' neighbors plus unbanned 'Damaged' neighbors.
    //    - Place the unambiguous trace if 'required.len() == 2' or 'possible.len() == 2',
    //      and mark 'any_changes = true'.
    //
    // 4. **Compute total cost:**
    //    Once no further changes occur, compute the final score with 'compute_cost'.
    let mut map = Matrix::<MapCell>::from_char_input(input);
    // Set of forced non-connected positions.
    // As every cell can have only 2 connections - once we create them
    // we ban all possible neighbor connections to it.
    let mut banned: HashSet<(Index, Index)> = HashSet::new();

    loop {
        let damaged_left = map
            .data
            .iter()
            .filter(|d| d.trace == Trace::Damaged)
            .count();

        if damaged_left == 0 {
            break;
        }

        // part 1 code:
        let mut any_changes = false;

        for y in 0..map.size.y {
            for x in 0..map.size.x {
                if map[y][x].trace != Trace::Damaged {
                    continue;
                }
                let pos = Index { x, y };

                // In Part 2, trace from each connected neighbor to find the other end of that trace chain
                if single_loop && damaged_left > 1 {
                    for d in [
                        Direction::Left,
                        Direction::Up,
                        Direction::Right,
                        Direction::Down,
                    ] {
                        let Some(adj) = pos.navigate_to(&map, &d) else {
                            continue;
                        };
                        if matches!(map[adj].trace, Trace::Obstruction | Trace::Damaged) {
                            continue;
                        }
                        let (c1, c2) = get_connections(&map[adj].trace);
                        if c1 != d.reverse() && c2 != d.reverse() {
                            continue;
                        }

                        // walk along resolved traces until finding another Damaged cell
                        let mut prev = pos;
                        let mut cur = adj;
                        while map[cur].trace != Trace::Damaged {
                            let (d1, d2) = get_connections(&map[cur].trace);
                            let next_dir = if cur.navigate_to(&map, &d1) == Some(prev) {
                                // Go in d1 - have the prev cell, so we
                                // came from d1 direction, so next direction is d2
                                d2
                            } else {
                                // The opposite
                                d1
                            };
                            prev = cur;
                            cur = cur.navigate_to(&map, &next_dir).unwrap();
                        }

                        // If that chain's other end is adjacent to 'pos', ban connecting them directly!
                        if cur != pos
                            // Check cur and pos are adj to each other
                            // Some Manhattan magic here
                            && ((cur.x as isize - pos.x as isize).abs()
                                + (cur.y as isize - pos.y as isize).abs()
                                == 1)
                            && banned.insert((pos, cur))
                        {
                            banned.insert((cur, pos));
                            any_changes = true;
                        }
                    }
                }

                if let Some((a, b)) = get_free_connections(pos, &map, Some(&banned)) {
                    map[y][x].trace = get_trace((a, b));
                    any_changes = true;
                }
            }
        }

        if !any_changes {
            break;
        }
    }

    Some(compute_cost(&map))
}

fn get_free_connections(
    pos: Index,
    map: &Matrix<MapCell>,
    banned: Option<&HashSet<(Index, Index)>>, // Part 2 only
) -> Option<(Direction, Direction)> {
    // The only change is banned set usage
    let mut required = Vec::new();
    let mut possible = Vec::new();

    for d in [
        Direction::Left,
        Direction::Up,
        Direction::Right,
        Direction::Down,
    ] {
        if let Some(adj) = pos.navigate_to(map, &d) {
            if banned.is_some_and(|b| b.contains(&(pos, adj))) {
                continue;
            }
            let adj_trace = &map[adj].trace;
            if *adj_trace == Trace::Obstruction {
                continue;
            }
            if *adj_trace == Trace::Damaged {
                possible.push(d);
                continue;
            }
            let adj_conn = get_connections(adj_trace);
            let needed = d.reverse();
            if needed == adj_conn.0 || needed == adj_conn.1 {
                required.push(d);
                possible.push(d);
            }
        }
    }

    if required.len() == 2 {
        Some((required[0], required[1]))
    } else if possible.len() == 2 {
        Some((possible[0], possible[1]))
    } else {
        None
    }
}

fn get_trace(free_connections: (Direction, Direction)) -> Trace {
    match free_connections {
        (Direction::Up, Direction::Down) | (Direction::Down, Direction::Up) => Trace::Vertical,
        (Direction::Left, Direction::Right) | (Direction::Right, Direction::Left) => {
            Trace::Horizontal
        }
        (Direction::Down, Direction::Right) | (Direction::Right, Direction::Down) => {
            Trace::LeftUpCorner
        }
        (Direction::Left, Direction::Down) | (Direction::Down, Direction::Left) => {
            Trace::RightUpCorner
        }
        (Direction::Up, Direction::Right) | (Direction::Right, Direction::Up) => {
            Trace::LeftDownCorner
        }
        (Direction::Left, Direction::Up) | (Direction::Up, Direction::Left) => {
            Trace::RightDownCorner
        }
        _ => panic!("Invalid connections: {:?}", free_connections),
    }
}

fn get_connections(trace: &Trace) -> (Direction, Direction) {
    match trace {
        Trace::Obstruction => panic!("No connections for Obstruction!"),
        Trace::Damaged => panic!("No connections for Damaged!"),
        Trace::Vertical => (Direction::Up, Direction::Down),
        Trace::Horizontal => (Direction::Left, Direction::Right),
        Trace::LeftUpCorner => (Direction::Down, Direction::Right),
        Trace::RightUpCorner => (Direction::Left, Direction::Down),
        Trace::LeftDownCorner => (Direction::Up, Direction::Right),
        Trace::RightDownCorner => (Direction::Left, Direction::Up),
    }
}

#[derive(Debug, Clone, PartialEq)]
enum Trace {
    Obstruction,
    Damaged,
    Vertical,
    Horizontal,
    LeftUpCorner,
    RightUpCorner,
    LeftDownCorner,
    RightDownCorner,
}

#[derive(Debug, Clone)]
struct MapCell {
    pub trace: Trace,
}

impl MapCell {
    pub fn new(trace: Trace) -> Self {
        MapCell { trace }
    }
}

impl From<char> for MapCell {
    fn from(value: char) -> Self {
        match value {
            '#' => MapCell::new(Trace::Obstruction),
            '.' => MapCell::new(Trace::Damaged),
            '|' => MapCell::new(Trace::Vertical),
            '-' => MapCell::new(Trace::Horizontal),
            'F' => MapCell::new(Trace::LeftUpCorner),
            '7' => MapCell::new(Trace::RightUpCorner),
            'L' => MapCell::new(Trace::LeftDownCorner),
            'J' => MapCell::new(Trace::RightDownCorner),
            _ => panic!("Unknown char in map data!"),
        }
    }
}

impl Display for MapCell {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let ch = match self.trace {
            Trace::Obstruction => '#',
            Trace::Damaged => '.',
            Trace::Vertical => '|',
            Trace::Horizontal => '-',
            Trace::LeftUpCorner => 'F',
            Trace::RightUpCorner => '7',
            Trace::LeftDownCorner => 'L',
            Trace::RightDownCorner => 'J',
        };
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
        assert_eq!(result, Some(290521));
    }

    #[test]
    fn test_part_one_2() {
        let result = part_one(&advent_of_code::template::read_file_input(
            "examples",
            DAY,
            "example_2.txt",
        ));
        assert_eq!(result, Some(50104));
    }

    #[test]
    fn test_part_one_3() {
        let result = part_one(&advent_of_code::template::read_file_input(
            "examples",
            DAY,
            "example_3.txt",
        ));
        assert_eq!(result, Some(1853455));
    }

    #[test]
    fn test_part_two_1() {
        let result = part_two(&advent_of_code::template::read_file_input(
            "examples",
            DAY,
            "example_1.txt",
        ));
        assert_eq!(result, Some(662985));
    }

    #[test]
    fn test_part_two_3() {
        let result = part_two(&advent_of_code::template::read_file_input(
            "examples",
            DAY,
            "example_3.txt",
        ));
        assert_eq!(result, Some(2663193));
    }
}
