use std::str::FromStr;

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
    // Main idea from https://github.com/michel-kraemer/adventofcode-rust/blob/main/2026/day11/src/main.rs
    // looks line superposition collapse-unwinding.
    // At each instruction we keep the list of ranges, that all produce desired input at this stage
    // and propagate it further. To prevent exp state blowup - just merge intervals.
    // So...
    // 1. Start at the end of the program with the target range `[2026..=2026]`.
    // 2. Step backward through each instruction, splitting active ranges into two branches:
    //    - True: invert the arithmetic action (shift or reflect) and intersect with the `if` guard.
    //    - False: keep the range unchanged and intersect with the negated `if` guard.
    // 3. Sort and merge overlapping/adjacent intervals after each step to prevent exponential blowup.
    // 4. Sum the sizes of all remaining disjoint intervals at the start: `sum(max - min + 1)`.

    let instructions: Vec<Operation> = input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.parse::<Operation>().expect("Expected operation"))
        .collect();
    let target_value = 2026;

    let mut current_restrictions = vec![Restriction {
        min_inc: target_value,
        max_inc: target_value,
    }];

    for op in instructions.iter().rev() {
        let mut next_restrictions = Vec::new();
        for r in &current_restrictions {
            next_restrictions.extend(r.next_restrictions(op));
        }
        current_restrictions = merge_restrictions(next_restrictions);
    }

    let total_count: i64 = current_restrictions
        .iter()
        .map(|r| r.max_inc - r.min_inc + 1)
        .sum();

    Some(total_count as u64)
}

fn merge_restrictions(mut ranges: Vec<Restriction>) -> Vec<Restriction> {
    if ranges.is_empty() {
        return ranges;
    }

    ranges.sort_by_key(|r| r.min_inc);

    let mut merged = vec![ranges[0]];
    for curr in ranges.into_iter().skip(1) {
        let last = merged.last_mut().unwrap();
        // Glue intervals ([1..=5] and [6..=10])
        if curr.min_inc <= last.max_inc + 1 {
            last.max_inc = last.max_inc.max(curr.max_inc);
        } else {
            merged.push(curr);
        }
    }

    merged
}

#[derive(Debug, Clone, Copy)]
struct Restriction {
    min_inc: i64,
    max_inc: i64,
}

impl Restriction {
    fn is_empty(&self) -> bool {
        self.min_inc > self.max_inc
    }

    fn intersect(&self, other: Self) -> Self {
        Self {
            min_inc: self.min_inc.max(other.min_inc),
            max_inc: self.max_inc.min(other.max_inc),
        }
    }

    fn next_restrictions(&self, op: &Operation) -> Vec<Restriction> {
        let mut next_restrictions = Vec::new();

        // Explore the "TRUE" branch for current instruction
        let mut true_branch_restrictions = match op.action {
            Action::AccPlus(c) => Restriction {
                // acc[1] = acc[0] + value
                // =>
                // acc[0] = acc[1] - value
                min_inc: self.min_inc.saturating_sub(c),
                max_inc: self.max_inc.saturating_sub(c),
            },
            Action::MinusAcc(c) => Restriction {
                // acc[1] = value - acc[0]
                // =>
                // acc[0] = value - acc[1]
                min_inc: c.saturating_sub(self.max_inc),
                max_inc: c.saturating_sub(self.min_inc),
            },
        };

        // As we are in true branch - if there is some condition - we should meet it
        // working with ints, so '>= a' is just '> a+1'
        if let Some((cmp, val)) = &op.condition {
            let cond_restrictions = match cmp {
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
            true_branch_restrictions = true_branch_restrictions.intersect(cond_restrictions);
        }

        if !true_branch_restrictions.is_empty() {
            // Restrictions not to strict - continue in the next state with them
            next_restrictions.push(true_branch_restrictions);
        }

        // False branch - instruction condition DO NOT met
        if let Some((cmp, val)) = &op.condition {
            let inv_cond_restriction = match cmp {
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
            let false_branch_restrictions = self.intersect(inv_cond_restriction);
            if !false_branch_restrictions.is_empty() {
                next_restrictions.push(false_branch_restrictions);
            }
        }

        next_restrictions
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
        // I am just too tired to write my own...
        // seems ok (for llm)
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
