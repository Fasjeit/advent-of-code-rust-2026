use std::{
    collections::{BTreeSet, HashMap, HashSet},
    fmt::Display,
};

use advent_of_code::advent_stdlib::{Direction, Index, Matrix, Size};

advent_of_code::solution!(6);

pub fn part_one(input: &str) -> Option<u64> {
    // General idea
    // Create a map.
    // Find a corner (only 2 connections).
    // Fill the first line of the map (going right) until we find a next corner (only 2 connections).
    // - delete the current nod's connections, mark all nods next to the current as priority nodes.
    // - go to the next node
    // When in corner - go down and change direction
    // - next node should be selected from the priority nodes, as we have no other way to distinguish
    // between the real edge and the existing row edge (with trimmed connections)
    // x--x--x--x
    // |  |  |  |
    // o--o--p--c <- when in current node - left node with priority will be used, not ?
    // |  |  |  |
    // o--o--o--?

    let mut connection_table = build_connection_table(input);
    let map = build_map(&mut connection_table, 1_000);
    //map.print();

    let map = trim_map(map);

    //map.print();
    //println!("{:?}", map.size);
    Some(map[map.size.y / 2][map.size.x / 2].id)
}

pub fn part_two(input: &str) -> Option<String> {
    // From target coordinates get two vectors 12 and 23
    // Rotate the map until map's vector and the target vectors are the same
    // Calculate and apply the linear shift.

    let result = solve_part_2(
        input,
        HashMap::from([(1, (47, 30)), (2, (29, 59)), (3, (56, 35))]),
        2026,
    );

    // need result with Display trait
    Some(format!("{},{}", result.0, result.1))
}

fn solve_part_2(
    input: &str,
    requested_coordinates: HashMap<u64, (u64, u64)>,
    requested_id: u64,
) -> (u64, u64) {
    // Create 2 vectors for coordinates (y,x)
    // 1-2
    // 2-3
    let vec12 = (
        requested_coordinates[&2].0 as i64 - requested_coordinates[&1].0 as i64,
        requested_coordinates[&2].1 as i64 - requested_coordinates[&1].1 as i64,
    );

    let vec23 = (
        requested_coordinates[&3].0 as i64 - requested_coordinates[&2].0 as i64,
        requested_coordinates[&3].1 as i64 - requested_coordinates[&2].1 as i64,
    );

    let mut connection_table = build_connection_table(input);

    let mut map = build_map(&mut connection_table, 1_000);
    map = trim_map(map);
    //map.print();
    let (mut map_vec12, mut map_vec23) = get_map_vec(&map);
    while map_vec12 != vec12 && map_vec23 != vec23 {
        map = rotate_map(&map);
        (map_vec12, map_vec23) = get_map_vec(&map);
    }
    //map.print();

    let map_index_1 = get_element_pos(&map, 1);
    let requested_index_1 = requested_coordinates[&1];
    let linear_shift = (
        requested_index_1.0 as i64 - map_index_1.y as i64,
        requested_index_1.1 as i64 - map_index_1.x as i64,
    );

    let map_index_requested = get_element_pos(&map, requested_id);
    (
        (map_index_requested.y as i64 + linear_shift.0) as u64,
        (map_index_requested.x as i64 + linear_shift.1) as u64,
    )
}

fn get_element_pos(map: &Matrix<MapCell>, id: u64) -> Index {
    map.get_index_from_position(
        map.data
            .iter()
            .enumerate()
            .find(|(_i, c)| c.id == id)
            .expect("Expected cell with id=={id}")
            .0,
    )
}

fn get_map_vec(map: &Matrix<MapCell>) -> ((i64, i64), (i64, i64)) {
    let map_index_1 = get_element_pos(map, 1);
    let map_index_2 = get_element_pos(map, 2);
    let map_index_3 = get_element_pos(map, 3);
    let map_vec12 = (
        (map_index_2.y as i64 - map_index_1.y as i64),
        (map_index_2.x as i64 - map_index_1.x as i64),
    );

    let map_vec23 = (
        (map_index_3.y as i64 - map_index_2.y as i64),
        (map_index_3.x as i64 - map_index_2.x as i64),
    );

    (map_vec12, map_vec23)
}

fn build_connection_table(input: &str) -> HashMap<u64, BTreeSet<u64>> {
    // used BTreeSet only for deterministic alg, HashSet will do as well.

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

    connection_table
}

fn rotate_map(map: &Matrix<MapCell>) -> Matrix<MapCell> {
    // rotation swaps x and y size
    let new_size = Size {
        x: map.size.y,
        y: map.size.x,
    };

    let result_data = vec![MapCell { id: 0 }; new_size.x * new_size.y];

    let mut result = Matrix {
        size: new_size,
        data: result_data,
    };

    for x in 0..map.size.x {
        for y in 0..map.size.y {
            // clockwise
            // (x, y) -> (map.size.y - 1 - y, x)
            result[map.size.y - 1 - y][x] = map[x][y].clone();
        }
    }

    result
}

#[allow(clippy::needless_range_loop)]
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
    let matrix_data = vec![MapCell { id: 0 }; max_size * max_size];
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
    let mut to_visit_priority: HashSet<u64> = HashSet::new();
    // Dirty trick to distinguish the corners and the last map line.
    let mut last_connected_to = 0;

    for _ in 0..max_size * max_size {
        // find next edge node
        //println!("Index [{current_index:?}]");
        let current_id = map[current_index].id;
        //println!("id [{current_id:?}]");
        let current_connected_to = table[&current_id].clone();

        // last line check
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

        //println!("dir [{dir:?}]");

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
        // delete current node connections
        for current_connected_to_node in current_connected_to.clone() {
            // remove back links for the current node
            if let Some(val) = table.get_mut(&current_connected_to_node) {
                val.remove(&current_id);
            };
            // add back links nodes to priority for future iterations
            // x - deleted nodes, c - current node, o - not visited nodes
            // x - x - c - o
            // |   |   |   |
            // p - p - p - o <- when in current node - left node with priority will be used
            // |   |   |   |
            // o - o - o - o
            to_visit_priority.insert(current_connected_to_node);
        }
        // remove link
        table.remove(&current_id);

        // Place in the map
        current_index = current_index.navigate_to_no_matrix(&dir);
        map[current_index].id = *next_node;

        //println!("Processing next cell: id [{next_node:?}]");
        //println!("Processing next cell: index [{current_index:?}]");
    }

    panic!("Cannot traverse the map!");
}

#[derive(Debug, Clone)]
pub struct MapCell {
    pub id: u64,
}

impl Display for MapCell {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let ch = char::from_digit((self.id % 10) as u32, 10).unwrap();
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
        let result = solve_part_2(
            &advent_of_code::template::read_file_input("examples", DAY, "example_1.txt"),
            HashMap::from([(1, (11, 20)), (2, (10, 22)), (3, (12, 20))]),
            7,
        );
        assert_eq!(result, (12, 22));
    }
}
