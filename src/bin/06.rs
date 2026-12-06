use std::{
    collections::{BTreeSet, HashMap, HashSet},
    fmt::Display,
};

use advent_of_code::advent_stdlib::{Direction, Index, Matrix, Size};

advent_of_code::solution!(6);

pub fn part_one(input: &str) -> Option<u64> {
    let mut connection_table: HashMap<u64, BTreeSet<u64>> = HashMap::new();
    input.trim_end().lines().for_each(|l| {
        let mut connection_data = l.split("-");
        let source: u64 = connection_data
            .next()
            .expect("Expecting source")
            .parse()
            .expect("Expected uint source");
        let destinations = connection_data.next().expect("Expecting destinations");
        let splitted_destinations = destinations.split(",");
        for destination_str in splitted_destinations {
            let destination: u64 = destination_str.parse().expect("Expecting uint destination");

            connection_table
                .entry(source)
                .and_modify(|e| {
                    e.insert(destination);
                })
                .or_insert({ BTreeSet::from([destination]) });

            connection_table
                .entry(destination)
                .and_modify(|e| {
                    e.insert(source);
                })
                .or_insert({ BTreeSet::from([source]) });
        }
    });

    let map = build_map(&mut connection_table, 1_000);
    map.print();

    let map = trim_map(map);

    map.print();
    println!("{:?}", map.size);
    Some(map[map.size.y / 2][map.size.x / 2].id)
}

pub fn part_two(input: &str) -> Option<u64> {
    None
}

fn trim_map(map: Matrix<MapCell>) -> Matrix<MapCell> {
    // find the first zero to get the size
    let mut x_dim = 0;
    for x in 0..map.size.x {
        if map[0][x].id == 0 {
            x_dim = x;
            break;
        }
    }

    let mut y_dim = 0;
    for y in 0..map.size.y {
        if map[y][0].id == 0 {
            y_dim = y;
            break;
        }
    }
    if y_dim == 0 || x_dim == 0 {
        panic!("Cannot get map size!")
    }

    let data: Vec<MapCell> = map.data.iter().filter(|d| d.id != 0).cloned().collect();
    Matrix {
        size: Size { x: x_dim, y: y_dim },
        data,
    }
}

fn build_map(table: &mut HashMap<u64, BTreeSet<u64>>, max_size: usize) -> Matrix<MapCell> {
    let matrix_data = vec![
        MapCell {
            visited: false,
            id: 0
        };
        max_size * max_size
    ];
    let mut map = Matrix {
        size: Size {
            x: max_size,
            y: max_size,
        },
        data: matrix_data,
    };

    // need to find a corner - node with only 2 connections
    let mut corner_ids: Vec<u64> = table
        .iter()
        .filter(|n| n.1.len() == 2)
        .map(|(k, _v)| *k)
        .collect();

    if corner_ids.len() != 4 {
        panic!("Cannot detect corners!");
    }

    corner_ids.sort();

    // Just "make" the map line by line
    // Starting fom corner going right until next corner,
    // going down on line

    // 4--9--2
    // |  |  |
    // 1--6--5
    // |  |  |
    // 3--8--7

    let mut current_index = Index { x: 0, y: 0 };
    map[current_index].id = corner_ids[0];
    map[current_index].visited = true;
    let mut to_visit_priority: HashSet<u64> = HashSet::new();
    //let mut dir = Direction::Right;
    //let mut last_line = false;
    let mut last_connected_to = 0;

    for _ in 0..max_size * max_size {
        // find next edge node
        println!("Index [{current_index:?}]");
        let current_id = map[current_index].id;
        println!("id [{current_id:?}]");
        let current_connected_to = table[&current_id].clone();

        // last line dirty check
        let last_line = last_connected_to == 1 && current_connected_to.len() == 1;
        last_connected_to = current_connected_to.len();

        let dir = if !last_line && current_connected_to.len() == 1 {
            // corner, not the first one, eol, go down
            Direction::Down
        } else if current_index.y.is_multiple_of(2) {
            Direction::Right
        } else {
            Direction::Left
        };

        println!("dir [{dir:?}]");

        // Find next node with priority or the first one
        let next_node = current_connected_to.iter().min_by_key(|c| {
            let is_priority =
                to_visit_priority.contains(c) && dir != Direction::Down && current_index.y > 0;
            (!is_priority, table[c].len())
        });

        if next_node.is_none() {
            // All connection traversed!
            return map;
        }

        let next_node = next_node.unwrap();

        // step into next node
        // delete current node
        for current_connected_to_node in current_connected_to.clone() {
            // remove back links for the current node
            if let Some(val) = table.get_mut(&current_connected_to_node) {
                val.remove(&current_id);
            };
            // add back links to priority for future iterations
            to_visit_priority.insert(current_connected_to_node);
        }
        // remove link
        table.remove(&current_id);

        // Place in the map
        current_index = current_index.navigate_to_no_matrix(&dir);
        map[current_index].visited = true;
        map[current_index].id = *next_node;

        println!("Processing next cell: id [{next_node:?}]");
        println!("Processing next cell: index [{current_index:?}]");
    }

    panic!("Cannot traverse the map!");
}

#[derive(Debug, Clone)]
pub struct MapCell {
    pub id: u64,
    pub visited: bool,
}

impl MapCell {
    pub fn new(visited: bool) -> Self {
        MapCell { visited, id: 0 }
    }
}

impl From<char> for MapCell {
    fn from(value: char) -> Self {
        match value {
            '.' => MapCell::new(false),
            'o' => MapCell::new(true),
            _ => panic!("Unknown char in map data!"),
        }
    }
}

impl Display for MapCell {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut ch = '.';
        if self.visited {
            ch = char::from_digit((self.id % 10) as u32, 10).unwrap();
        }
        write!(f, "{}", ch)
    }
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
        assert_eq!(result, Some(6));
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
