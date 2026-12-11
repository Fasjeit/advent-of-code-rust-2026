use std::{
    collections::{HashSet, VecDeque, btree_map::Values},
    str::FromStr,
};

advent_of_code::solution!(11);

pub fn part_one(input: &str) -> Option<u64> {
    let instructions = input
        .lines()
        .map(|l| l.parse::<Operation>().expect("Expected operation"));

    let mut acc = 2026;
    instructions.for_each(|i| i.exe(&mut acc));
    Some(acc as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    let instructions: Vec<Operation> = input
        .lines()
        .map(|l| l.parse::<Operation>().expect("Expected operation"))
        .collect();
    let target_value = 2026;

    // State - instruction counter
    //       - restriction: result >= value
    //       - restriction: result <= value

    let initial_state = State {
        instruction_pointer: instructions.len(),
        restriction: Restriction {
            min_inc: target_value,
            max_inc: target_value,
        },
    };

    let mut state_to_visit = vec![initial_state];
    let mut valid_inputs = Vec::new();

    let mut min_state = u64::MAX;

    while let Some(state) = state_to_visit.pop() {
        if state.instruction_pointer < min_state as usize {
            min_state = state.instruction_pointer as u64;
            println!("Exploring {min_state}")
        }

        if state.instruction_pointer == 0 {
            valid_inputs.push(state.restriction);
            continue;
        }

        let instruction = &instructions[state.instruction_pointer - 1];
        state_to_visit.extend(state.next_state(instruction));
    }

    Some(get_restricted_inputs_count(&valid_inputs))
}

fn get_restricted_inputs_count(restrictions: &[Restriction]) -> u64 {
    dbg!("Start merging...");
    // restrictions may intersect, so just use Hashset
    // to avoid even more math
    let resulted_set: HashSet<i64> = restrictions
        .iter()
        .flat_map(|r| r.get_possible_values())
        .collect();

    resulted_set.len() as u64
}

impl State {
    fn next_state(&self, op: &Operation) -> Vec<State> {
        let mut next_states = Vec::new();

        // Explore the "TRUE" branch for current instruction
        let mut true_branch_restrictions = match op.action {
            Action::AccPlus(c) => Restriction {
                // acc[1] = acc[0] + value
                // =>
                // acc[0] = acc[1] - value
                min_inc: self.restriction.min_inc.saturating_sub(c),
                max_inc: self.restriction.max_inc.saturating_sub(c),
            },
            Action::MinusAcc(c) => Restriction {
                // acc[1] = value - acc[0]
                // =>
                // acc[0] = value - acc[1]
                min_inc: c.saturating_sub(self.restriction.max_inc),
                max_inc: c.saturating_sub(self.restriction.min_inc),
            },
        };

        // As we are in true branch - if there is some condition - we should meet it
        // working with ints, so '>= a' is just '> a+1'
        if let Some((cmp, val)) = &op.condition {
            let cond_range = match cmp {
                Cmp::Less => Restriction {
                    // acc < val
                    min_inc: i64::MIN,
                    max_inc: val - 1,
                },
                Cmp::Greater => Restriction {
                    // acc > val
                    min_inc: val + 1,
                    max_inc: i64::MAX,
                },
            };
            true_branch_restrictions = true_branch_restrictions.intersect(cond_range);
        }

        if !true_branch_restrictions.is_empty() {
            // Restrictions not to strict - continue in the next state with them
            next_states.push(State {
                instruction_pointer: self.instruction_pointer - 1,
                restriction: true_branch_restrictions,
            });
        }

        // False branch - instruction condition DO NOT met
        if let Some((cmp, val)) = &op.condition {
            let inv_cond_range = match cmp {
                Cmp::Less => Restriction {
                    // acc < val -> acc >= val
                    min_inc: *val,
                    max_inc: i64::MAX,
                },
                Cmp::Greater => Restriction {
                    // acc > val -> acc <= val
                    min_inc: i64::MIN,
                    max_inc: *val,
                },
            };
            let false_branch_restrictions = self.restriction.intersect(inv_cond_range);
            if !false_branch_restrictions.is_empty() {
                next_states.push(State {
                    instruction_pointer: self.instruction_pointer - 1,
                    restriction: false_branch_restrictions,
                });
            }
        }

        next_states
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct State {
    instruction_pointer: usize,
    restriction: Restriction,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Restriction {
    min_inc: i64,
    max_inc: i64,
}

impl Restriction {
    fn no_restriction() -> Self {
        Self {
            min_inc: i64::MIN,
            max_inc: i64::MAX,
        }
    }

    fn is_better(&self, other: Self) -> bool {
        self.min_inc <= other.min_inc && self.max_inc >= other.max_inc
    }

    fn is_empty(&self) -> bool {
        self.min_inc > self.max_inc
    }

    fn intersect(&self, other: Self) -> Self {
        Self {
            min_inc: self.min_inc.max(other.min_inc),
            max_inc: self.max_inc.min(other.max_inc),
        }
    }

    fn get_possible_values(&self) -> Vec<i64> {
        (self.min_inc..=self.max_inc).collect()
    }
}

impl Operation {
    fn exe(&self, acc: &mut i64) {
        if let Some((cmd, value)) = &self.condition {
            match cmd {
                Cmp::Less => {
                    if *acc >= *value {
                        return;
                    }
                }
                Cmp::Greater => {
                    if *acc <= *value {
                        return;
                    }
                }
            }
        }

        match self.action {
            Action::AccPlus(value) => *acc += value,
            Action::MinusAcc(value) => *acc = value - *acc,
        }
    }
}

#[derive(Debug, PartialEq)]
enum Cmp {
    Less,    // <
    Greater, // >
}

#[derive(Debug, PartialEq)]
enum Action {
    AccPlus(i64),  // acc = acc + X
    MinusAcc(i64), // acc = X - acc
}

#[derive(Debug, PartialEq)]
struct Operation {
    action: Action,
    condition: Option<(Cmp, i64)>,
}

impl FromStr for Operation {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.trim();

        let (action_part, cond_part) = match s.split_once(" if ") {
            Some((act, cond)) => (act.trim(), Some(cond.trim())),
            None => (s, None),
        };

        let condition = match cond_part {
            Some(c) => {
                let c = c.strip_prefix("acc").ok_or("Expecting 'acc'")?.trim();
                if let Some(val_str) = c.strip_prefix('<') {
                    let val = val_str.trim().parse::<i64>().map_err(|e| e.to_string())?;
                    Some((Cmp::Less, val))
                } else if let Some(val_str) = c.strip_prefix('>') {
                    let val = val_str.trim().parse::<i64>().map_err(|e| e.to_string())?;
                    Some((Cmp::Greater, val))
                } else {
                    return Err(format!("Unknown Cmp operator '{}'", c));
                }
            }
            None => None,
        };

        let rhs = action_part
            .strip_prefix("acc")
            .and_then(|rest| rest.trim().strip_prefix('='))
            .ok_or("Expecting 'acc ='")?
            .trim();

        let action = if let Some(val_str) = rhs.strip_prefix("acc") {
            let val_str = val_str
                .trim()
                .strip_prefix('+')
                .ok_or("Expect '+' after 'acc'")?;
            let val = val_str.trim().parse::<i64>().map_err(|e| e.to_string())?;
            Action::AccPlus(val)
        } else if let Some(val_str) = rhs.strip_suffix("acc") {
            let val_str = val_str
                .trim()
                .strip_suffix('-')
                .ok_or("Expect '-' before 'acc'")?;
            let val = val_str.trim().parse::<i64>().map_err(|e| e.to_string())?;
            Action::MinusAcc(val)
        } else {
            return Err(format!("Unknown operation: '{}'", rhs));
        };

        Ok(Operation { action, condition })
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
        assert_eq!(result, Some(3545));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file_input(
            "examples",
            DAY,
            "example_1.txt",
        ));
        assert_eq!(result, Some(40));
    }
}
