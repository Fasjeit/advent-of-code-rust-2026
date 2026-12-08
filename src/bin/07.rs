use std::collections::HashMap;

advent_of_code::solution!(7);

pub fn part_one(input: &str) -> Option<String> {
    let mut instruction_map: HashMap<String, Instruction> = HashMap::new();

    input.trim_end().lines().for_each(|l| {
        add_to_instruction_map(l, &mut instruction_map);
    });

    let mut found_locations: HashMap<String, (i64, i64)> = HashMap::new();

    let target = "SHOVEL".to_string();
    let result = find_location(&target, &instruction_map, &mut found_locations);

    Some(format!("{},{}", result.0, result.1))
}

#[allow(clippy::needless_range_loop)]
pub fn part_two(input: &str) -> Option<String> {
    // 1 - the input does not have all point as keys, so we need to include the reverse instructions
    // BUT the resulting naive recursive solution (O(b^d) see solve_part_2_very_slow) exploring every path several times.
    // BUT if we event make it iterative one (in linear time) and improve memoization it STILL WILL NOT WORK
    // (see day7par2_sol_google_iterative file, tested via LLM generation to see, if we can even try it this way).
    // It won't work because... the input contains coupled linear equations:  two or more unknown variables
    // depend on each other simultaneously.
    // EX: B is between A and C
    //     C is (dy, dx) from B
    //     A at (x, y)
    // To find B we need both A and C
    // A is known
    // To find C we need B.

    // So.. linear algebra!
    // matrix representation
    //    A   B   C
    // |  1   0   0 |   | Av |   |  4,  10 |
    // | -1   2  -1 | x | Bv | = |  0,  0  |
    // |  0  -1   1 |   | Cv |   | -2,  6  |
    //
    // next do Gauss elimination algo...
    // bellow is google's algo, need to rewrite it manually some day...
    let mut ids: HashMap<String, usize> = HashMap::new();
    let mut get_id = |name: &str| -> usize {
        let next = ids.len();
        *ids.entry(name.trim().to_string()).or_insert(next)
    };

    // Store equations as (row_coefficients, rhs_y, rhs_x)
    #[allow(clippy::type_complexity)]
    let mut raw_eqs: Vec<(Vec<(usize, f64)>, f64, f64)> = Vec::new();

    for line in input.trim_end().lines() {
        if let Some((name, pos_str)) = line.split_once(" is at ") {
            let (y_str, x_str) = pos_str.split_once(',')?;
            let id = get_id(name);
            raw_eqs.push((
                vec![(id, 1.0)],
                y_str.trim().parse().ok()?,
                x_str.trim().parse().ok()?,
            ));
        } else if let Some((name, rest)) = line.split_once(" is ") {
            if let Some((t1, t2)) = rest
                .strip_prefix("between ")
                .and_then(|r| r.split_once(" and "))
            {
                // 2 * name - t1 - t2 = 0
                let (id_m, id_a, id_b) = (get_id(name), get_id(t1), get_id(t2));
                raw_eqs.push((vec![(id_m, 2.0), (id_a, -1.0), (id_b, -1.0)], 0.0, 0.0));
            } else if let Some((pos_str, target)) = rest.split_once(" from ") {
                // name - target = (dy, dx)
                let (y_str, x_str) = pos_str.split_once(',')?;
                let (id_a, id_b) = (get_id(name), get_id(target));
                raw_eqs.push((
                    vec![(id_a, 1.0), (id_b, -1.0)],
                    y_str.trim().parse().ok()?,
                    x_str.trim().parse().ok()?,
                ));
            }
        }
    }

    let n = ids.len();
    let x_id = *ids.get("X")?;
    let m = raw_eqs.len();

    // Build augmented matrix [A | rhs_y | rhs_x] of size m x (n + 2)
    let mut mat = vec![vec![0.0_f64; n + 2]; m];
    for (r, (terms, ry, rx)) in raw_eqs.into_iter().enumerate() {
        for (col, coeff) in terms {
            mat[r][col] += coeff;
        }
        mat[r][n] = ry;
        mat[r][n + 1] = rx;
    }

    // Gauss-Jordan elimination to Reduced Row Echelon Form (RREF)
    let mut pivot_row = 0;
    for col in 0..n {
        if pivot_row >= m {
            break;
        }
        // Find largest pivot for numerical stability
        let mut best = pivot_row;
        for r in (pivot_row + 1)..m {
            if mat[r][col].abs() > mat[best][col].abs() {
                best = r;
            }
        }
        if mat[best][col].abs() < 1e-9 {
            continue;
        }
        mat.swap(pivot_row, best);

        let div = mat[pivot_row][col];
        for c in col..(n + 2) {
            mat[pivot_row][c] /= div;
        }

        for r in 0..m {
            if r != pivot_row && mat[r][col].abs() > 1e-9 {
                let factor = mat[r][col];
                for c in col..(n + 2) {
                    mat[r][c] -= factor * mat[pivot_row][c];
                }
            }
        }
        pivot_row += 1;
    }

    // Find the row where variable `x_id` has its pivot 1.0
    for row in &mat {
        if (row[x_id] - 1.0).abs() < 1e-6 {
            let y = row[n].round() as i64;
            let x = row[n + 1].round() as i64;
            return Some(format!("{y},{x}"));
        }
    }

    None
}

// fn solve_part_2_very_slow(input: &str) -> Option<String> {
//     // 1. New instruction: twice-as-long (x)
//     // C between A and B <=> Ax BC <=> Bx AC
//     // A...C...B
//     // 2. One key can have multiple instructions
//     // 3. When processing instruction A is (y,x) from B also add instruction B is (-y,-x) from A
//     // 4. When processing instruction C between A and B also add 2 twice-as-long instructions

//     let mut instruction_map: HashMap<String, Vec<Instruction>> = HashMap::new();

//     input.trim_end().lines().for_each(|l| {
//         add_to_instruction_map_2(l, &mut instruction_map);
//     });

//     let mut found_locations: HashMap<String, (i64, i64)> = HashMap::new();
//     let mut visited: HashSet<String> = HashSet::new();

//     let target = "X".to_string();
//     let result = find_location_2(
//         &target,
//         &instruction_map,
//         &mut found_locations,
//         &mut visited,
//     )
//     .unwrap();

//     Some(format!("{},{}", result.0, result.1))
// }

// fn find_location_2(
//     item: &str,
//     instruction_map: &HashMap<String, Vec<Instruction>>,
//     found: &mut HashMap<String, (i64, i64)>,
//     visited: &mut HashSet<String>,
// ) -> Option<(i64, i64)> {
//     if found.contains_key(item) {
//         return Some(found[item]);
//     }
//     //println!("Processing {item}");
//     //dbg!(&instruction_map);
//     if !instruction_map.contains_key(item) {
//         return None;
//     }

//     if !visited.insert(item.to_string()) {
//         // recursion path
//         // to detect and break cycles
//         // A -> B, B -> A
//         return None;
//     }

//     for instruction in &instruction_map[item] {
//         let found_location = match instruction {
//             Instruction::IsAt((y, x)) => Some((*y, *x)),
//             Instruction::IsFrom(((dy, dx), target)) => {
//                 if let Some((target_y, target_x)) =
//                     find_location_2(target, instruction_map, found, visited)
//                 {
//                     Some((target_y + *dy, target_x + *dx))
//                 } else {
//                     None
//                 }
//             }
//             Instruction::IsBetween((target_1, target_2)) => {
//                 if let (Some((target_1_y, target_1_x)), Some((target_2_y, target_2_x))) = (
//                     find_location_2(target_1, instruction_map, found, visited),
//                     find_location_2(target_2, instruction_map, found, visited),
//                 ) {
//                     let y = (target_1_y + target_2_y) / 2;
//                     let x = (target_1_x + target_2_x) / 2;

//                     Some((y, x))
//                 } else {
//                     None
//                 }
//             }
//             Instruction::IsTwiceAsLong((target_1, target_2)) => {
//                 if let (Some((target_1_y, target_1_x)), Some((target_2_y, target_2_x))) = (
//                     find_location_2(target_1, instruction_map, found, visited),
//                     find_location_2(target_2, instruction_map, found, visited),
//                 ) {
//                     let y = 2 * target_2_y - target_1_y;
//                     let x = 2 * target_2_x - target_1_x;

//                     Some((y, x))
//                 } else {
//                     None
//                 }
//             }
//         };
//         if let Some(l) = found_location {
//             found.insert(item.to_string(), l);
//             visited.remove(item);
//             return found_location;
//         }
//     }

//     visited.remove(item);
//     None
// }

fn find_location(
    item: &str,
    instruction_map: &HashMap<String, Instruction>,
    found: &mut HashMap<String, (i64, i64)>,
) -> (i64, i64) {
    if found.contains_key(item) {
        return found[item];
    }
    //println!("Processing {item}");
    //dbg!(&instruction_map);
    if !instruction_map.contains_key(item) {
        panic!("NO KEY for [{item}]!!!")
    }
    let found_location = match &instruction_map[item] {
        Instruction::IsAt((y, x)) => (*y, *x),
        Instruction::IsFrom(((dy, dx), target)) => {
            let (target_y, target_x) = find_location(target, instruction_map, found);
            (target_y + *dy, target_x + *dx)
        }
        Instruction::IsBetween((target_1, target_2)) => {
            let (target_1_y, target_1_x) = find_location(target_1, instruction_map, found);
            let (target_2_y, target_2_x) = find_location(target_2, instruction_map, found);

            let y = (target_1_y + target_2_y) / 2;
            let x = (target_1_x + target_2_x) / 2;

            (y, x)
        }
        Instruction::IsTwiceAsLong(_) => panic!("Unsupported in part 1"),
    };
    found.insert(item.to_string(), found_location);
    found_location
}

#[allow(clippy::enum_variant_names, dead_code)]
#[derive(Debug, Clone)]
enum Instruction {
    IsAt((i64, i64)),
    IsFrom(((i64, i64), String)),
    IsBetween((String, String)),
    IsTwiceAsLong((String, String)), //part slow 2 only
}

// fn add_to_instruction_map_2(s: &str, map: &mut HashMap<String, Vec<Instruction>>) {
//     if s.contains("is at") {
//         let split: Vec<&str> = s.split(" is at ").collect();
//         let name = split[0];
//         let pos_str = split[1];
//         let pos_split: Vec<&str> = pos_str.split(",").collect();
//         let y: i64 = pos_split[0].parse().expect("Expected int pos");
//         let x: i64 = pos_split[1].parse().expect("Expected int pos");

//         let instructions = vec![Instruction::IsAt((y, x))];

//         map.entry(name.to_string())
//             .and_modify(|e| instructions.iter().for_each(|i| e.push(i.clone())))
//             .or_insert(instructions);
//     } else if s.contains("from") {
//         let split: Vec<&str> = s.split(" is ").collect();
//         let name = split[0];
//         let pos_target_split: Vec<&str> = split[1].split(" from ").collect();
//         let pos_str = pos_target_split[0];
//         let pos_split: Vec<&str> = pos_str.split(",").collect();
//         let y: i64 = pos_split[0].parse().expect("Expected int pos");
//         let x: i64 = pos_split[1].parse().expect("Expected int pos");
//         let target = pos_target_split[1];

//         let instruction = Instruction::IsFrom(((y, x), target.to_string()));

//         map.entry(name.to_string())
//             .and_modify(|e| e.push(instruction.clone()))
//             .or_insert(vec![instruction]);

//         let instruction_rev = Instruction::IsFrom(((-y, -x), name.to_string()));

//         map.entry(target.to_string())
//             .and_modify(|e| e.push(instruction_rev.clone()))
//             .or_insert(vec![instruction_rev]);
//     } else if s.contains("is between") {
//         let split: Vec<&str> = s.split(" is between ").collect();
//         let name = split[0];
//         let targets_split: Vec<&str> = split[1].split(" and ").collect();
//         let target_a = targets_split[0];
//         let target_b = targets_split[1];

//         let instruction = Instruction::IsBetween((target_a.to_string(), target_b.to_string()));

//         map.entry(name.to_string())
//             .and_modify(|e| e.push(instruction.clone()))
//             .or_insert(vec![instruction]);

//         let instruction_rev_a =
//             Instruction::IsTwiceAsLong((target_b.to_string(), name.to_string()));
//         map.entry(target_a.to_string())
//             .and_modify(|e| e.push(instruction_rev_a.clone()))
//             .or_insert(vec![instruction_rev_a]);

//         let instruction_rev_b =
//             Instruction::IsTwiceAsLong((target_a.to_string(), name.to_string()));
//         map.entry(target_b.to_string())
//             .and_modify(|e| e.push(instruction_rev_b.clone()))
//             .or_insert(vec![instruction_rev_b]);
//     } else {
//         panic!("Cannot parse instruction!")
//     };
// }

fn add_to_instruction_map(s: &str, map: &mut HashMap<String, Instruction>) {
    if s.contains("is at") {
        let split: Vec<&str> = s.split(" is at ").collect();
        let name = split[0];
        let pos_str = split[1];
        let pos_split: Vec<&str> = pos_str.split(",").collect();
        let y: i64 = pos_split[0].parse().expect("Expected int pos");
        let x: i64 = pos_split[1].parse().expect("Expected int pos");

        map.insert(name.to_string(), Instruction::IsAt((y, x)));
    } else if s.contains("from") {
        let split: Vec<&str> = s.split(" is ").collect();
        let name = split[0];
        let pos_target_split: Vec<&str> = split[1].split(" from ").collect();
        let pos_str = pos_target_split[0];
        let pos_split: Vec<&str> = pos_str.split(",").collect();
        let y: i64 = pos_split[0].parse().expect("Expected int pos");
        let x: i64 = pos_split[1].parse().expect("Expected int pos");
        let target = pos_target_split[1];

        map.insert(
            name.to_string(),
            Instruction::IsFrom(((y, x), target.to_string())),
        );
    } else if s.contains("is between") {
        let split: Vec<&str> = s.split(" is between ").collect();
        let name = split[0];
        let targets_split: Vec<&str> = split[1].split(" and ").collect();
        let target_1 = targets_split[0];
        let target_2 = targets_split[1];

        map.insert(
            name.to_string(),
            Instruction::IsBetween((target_1.to_string(), target_2.to_string())),
        );
    } else {
        panic!("Cannot parse instruction!")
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
        assert_eq!(result, Some("10185,13797".to_string()));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file_input(
            "examples",
            DAY,
            "example_2.txt",
        ));
        assert_eq!(result, Some("12,12".to_string()));
    }
}
