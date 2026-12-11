use clap::Parser;
use std::collections::BTreeSet;
use std::fs;
use std::time::Instant;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Input file
    #[arg(short, long)]
    input: String,
}

fn main() {
    let args = Args::parse();
    let start = Instant::now();
    let contents = fs::read_to_string(args.input).expect("Should have been able to read the file");
    let res = read_contents(&contents);
    println!("\n########################");
    println!("Part 1 answer is {}", res.0);
    println!("Part 2 answer is {}", res.1);
    let elapsed = start.elapsed();
    println!("Execution lasted {elapsed:.2?}");
    // 23209102354780 is too low
    // 46418204709560 is too low
    // 46418204709560 is too low
    // 92836409419120 is too low
    // 185672818838240 is ?
}

#[derive(Debug, Eq, PartialEq, Clone, Copy)]
enum Instruction {
    Add(i64, Condition),
    Subtract(i64, Condition),
}

#[derive(Debug, Eq, PartialEq, Copy, Clone)]
enum Condition {
    Larger(i64),
    Smaller(i64),
    Empty,
}

impl Condition {
    fn check(self, x: i64) -> bool {
        match self {
            Self::Empty => true,
            Self::Larger(y) => x > y,
            Self::Smaller(y) => x < y,
        }
    }
}

impl Instruction {
    fn new(str: &str) -> Self {
        let parts = str.split_whitespace().collect::<Vec<_>>();
        assert!(parts.len() == 5 || parts.len() == 9);
        let condition = if parts.len() == 5 {
            Condition::Empty
        } else {
            let y = parts[8].parse::<i64>().unwrap();
            if parts[7] == "<" {
                Condition::Smaller(y)
            } else {
                Condition::Larger(y)
            }
        };
        if parts[3] == "+" {
            let y = parts[4].parse::<i64>().unwrap();
            Self::Add(y, condition)
        } else {
            let y = parts[2].parse::<i64>().unwrap();
            Self::Subtract(y, condition)
        }
    }

    fn apply(&self, acc: i64) -> i64 {
        match self {
            Self::Add(y, cond) =>  {
                if cond.check(acc) {
                    acc + y
                } else {
                    acc
                }
            }
            Self::Subtract(y, cond) => {
                if cond.check(acc) {
                    y - acc
                } else {
                    acc
                }
            }
        }
    }

    fn apply_inverse(self, out: i64) -> Vec<i64> {
        let mut output = Vec::new();

        let (changed_in, condition) = match self {
            Self::Add(y, cond) => {
                (out - y, cond)
            }
            Self::Subtract(y, cond) => {
                (y - out, cond)
            }
        };

        match condition {
            Condition::Larger(y) =>  {
                if y < changed_in {
                    output.push(changed_in);
                }
                if out <= y { // Output could have changed constant
                    output.push(out);
                }
            }
            Condition::Smaller(y) => {
                if y > changed_in {
                    output.push(changed_in);
                }
                if out >= y { // Output could have changed constant
                    output.push(out);
                }
            }
            Condition::Empty => {
                output.push(changed_in);
            }
        };
        output
    }

    fn apply_inverse_range(self, range: (i64, i64)) -> Vec<(i64, i64)> {
        let mut output = Vec::new();
        // First calculate range ignoreing any condition
        let (range_c, condition) = match self {
            Self::Add(y, cond) => {
                ((range.0 - y, range.1 - y), cond)
            }
            Self::Subtract(y, cond) => {
                ((y - range.1, y - range.0), cond)
            }
        };
        if condition == Condition::Empty {
            output.push(range_c);
            return output;
        }
        let range_from_change = match condition {
            // Remove portion of range that is equal or smaller than y
            Condition::Larger(y) => {
                if y < range_c.0 { // All of range is valid
                    Some(range_c)
                } else if y >= range_c.1 { // All of the range is invalid, since none of it would match the condition
                    None
                } else {
                    Some((y + 1, range_c.1)) // Remove bottom of range
                }
            }
            Condition::Smaller(y) => {
                if y > range_c.1 { // All of range is valid
                    Some(range_c)
                } else if y <= range_c.1 { // All of the range is invalid, since none of it would match the condition
                    None
                } else {
                    Some((range_c.0, y-1)) // Remove top of range, including y
                }
            }
            Condition::Empty => {panic!();}
        };
        if let Some(r) = range_from_change {
            output.push(r)
        }


        let range_from_const = match condition {
            // Remove portion of range that is larger than y, since this would have changed
            Condition::Larger(y) => {
                if y >= range.1 { // All of range would stay constant
                    Some(range)
                } else if y < range.0 { // All of the range would match condition
                    None
                } else {
                    Some((range.0, y)) // Remove top of range, starting from y + 1
                }
            }
            Condition::Smaller(y) => {
                if y <= range.0 { // All of range would stay constant
                    Some(range)
                } else if y > range.1 { // All of the range would match condition
                    None
                } else {
                    Some((y, range.1)) // Remove bottom of range, up to y - 1
                }
            }
            Condition::Empty => {panic!();}
        };
        if let Some(r) = range_from_const {
            output.push(r)
        }
        if output.len() >1 {
            output.sort_by_key(|r| r.0); // sort by the star
            let first = output[0];
            let second = output[1];
            if second.0 <= first.1 + 1 { // Ranges touch
                //println!("Overlap");
                // For example (0, 5) and (6,10)
                // Or (0, 5) and (0,10)
                // Or (0, 10) and (3,7)
                // => Combine ranges
                output = vec![(first.0, second.1.max(first.1))];
            }
        }
        output
    }
}

// For example 
// acc = acc + 10 if acc < 20
//

fn read_contents(cont: &str) -> (i64, i64) {
    let instructions = cont
        .lines()
        .map(Instruction::new)
        .collect::<Vec<_>>();

    let part1 = get_part1(&instructions);
    let inst_rev = instructions.iter().rev().copied().collect::<Vec<_>>();
    let part2 = get_part2(&inst_rev[..70]);
    let part2 = get_rec(&inst_rev, (2026, 2026));
    (part1, part2)
}

fn get_part1(instructions: &[Instruction]) -> i64 {
    let mut x = 2026;
    for inst in instructions {
        x = inst.apply(x);
    }
    x
}

fn get_part2_tmp(instructions: &[Instruction]) -> i64 {
    let mut output = BTreeSet::new();
    output.insert(2026);
    let mut j = 0;
    for inst in instructions.iter() {
        j += 1;
        let mut new_output = BTreeSet::new();
        for o in output {
            for x in inst.apply_inverse(o) {
                new_output.insert(x);
            }
        }
        output = new_output;
        println!("{}/{} Current count: {}", j, instructions.len(), output.len());
    }
    output.len() as i64
}

fn range_len(range: (i64, i64)) -> i64 {
    range.1 - range.0 + 1
}

fn get_part2(instructions: &[Instruction]) -> i64 {
    let mut ranges = Vec::new();
    ranges.push((2026, 2026));
    let mut j = 0;
    for inst in instructions.iter() {
        j += 1;
        let mut new_ranges = Vec::new();
        for r in ranges {
            for x in inst.apply_inverse_range(r) {
                if range_len(r) > range_len(x) {
                    println!("Range got shorter from {r:?} to {x:?} in instruction {inst:?}"); 
                }
                new_ranges.push(x);
            }
        }
        new_ranges.sort_by_key(|r| r.0); // sort by the start

        ranges = Vec::new();
        let mut prev: Option<(i64, i64)> = None;
        for r in new_ranges{
            if let Some(p) = prev {
                if r.0 <= p.1 + 1 {
                    //println!("Combine {p:?} and {r:?} to {:?}", (p.0, r.1));
                    prev = Some((p.0, r.1));
                } else {
                    ranges.push(p);
                    prev = Some(r);
                }
            } else {
                prev = Some(r);
            }
        }
        ranges.push(prev.unwrap());
        let numbers = ranges.iter().map(|(a,b)| b - a + 1).sum::<i64>();
        println!("{}/{} Current count: {:} with {:} numbers", j, instructions.len(), ranges.len(), numbers);
    }
    //dbg!(&ranges);
    ranges.iter().map(|(a,b)| b - a + 1).sum()
}

fn get_rec(instructions: &[Instruction], range_in: (i64, i64)) -> i64 {
    if instructions.is_empty() {
        return range_in.1 - range_in.0 + 1;
    }
    let mut out = 0; 
    let ranges = instructions[0].apply_inverse_range(range_in);
    for range in ranges {
        out += get_rec(&instructions[1..], range)
    }
    if instructions.len() > 100 {
        println!("{}: out: {out}", instructions.len());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1() {
        let a = "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";
        assert_eq!(read_contents(&a).0, 3545);
    }

    #[test]
    fn part2() {
        let a = "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";

        let instructions = a
            .lines()
            .map(Instruction::new)
            .collect::<Vec<_>>();

        let inst_add = Instruction::new("acc = acc + -359");

        let inst_sub = Instruction::new("acc = 3937 - acc");

        assert_eq!(inst_add.apply_inverse(1000), vec![1359]);
        assert_eq!(inst_sub.apply_inverse(1000), vec![2937]);
        assert_eq!(inst_add.apply_inverse(2026), vec![2385]);
        let inst2 = Instruction::new("acc = 4769 - acc if acc < 2385");

        assert_eq!(inst2.apply_inverse(2385), vec![2384, 2385]);
        assert_eq!(inst2.apply_inverse_range((2385_i64, 2385_i64)), vec![(2384, 2385)]);

        let inst_rev = instructions.iter().rev().copied().collect::<Vec<_>>();

        assert_eq!(get_part2(&inst_rev), 40);

        assert_eq!(get_part2(&inst_rev[..3]), get_rec(&inst_rev[..3], (2026, 2026)));


        let int = Instruction::new("acc = acc + 4008 if acc > 13775");
        //assert!(int.apply_inverse_range([-9326, 56209]), 

        assert_eq!(read_contents(&a).1, 40);
    }
}
