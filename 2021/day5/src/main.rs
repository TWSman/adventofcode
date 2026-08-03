use clap::Parser;
use shared::AllDir;
use shared::Vec2D;
use std::collections::BTreeMap;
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
}

#[derive(Debug)]
struct Line {
    direction: AllDir,
    start: Vec2D,
    end: Vec2D,
}

impl Line {
    fn new(ln: &str) -> Self {
        let (a, b) = ln.split_once(" -> ").unwrap();
        let start = Vec2D::from_string(a);
        let end = Vec2D::from_string(b);

        // Check that the line follows one of the 8 cardinal/intercardinal directions
        let dx = (end.x - start.x).abs();
        let dy = (end.y - start.y).abs();
        assert!(dx == dy || dx == 0 || dy == 0);

        let direction = if start.x == end.x {
            if start.y > end.y {
                AllDir::S
            } else {
                AllDir::N
            }
        } else if start.y == end.y {
            if start.x > end.x {
                AllDir::W
            } else {
                AllDir::E
            }
        } else if start.x > end.x {
            if start.y > end.y {
                AllDir::SW
            } else {
                AllDir::NW
            }
        } else if start.y > end.y {
            AllDir::SE
        } else {
            AllDir::NE
        };
        Self {
            direction,
            start,
            end,
        }
    }
}

fn read_contents(cont: &str) -> (i64, i64) {
    let list = cont.lines().map(Line::new).collect::<Vec<_>>();
    let part1 = get_overlaps(&list, true);
    let part2 = get_overlaps(&list, false);
    (part1, part2)
}

fn get_overlaps(list: &[Line], part1: bool) -> i64 {
    let mut counts: BTreeMap<Vec2D, usize> = BTreeMap::new();
    for line in list {
        // For part 1 only consider horizontal and vertical lines
        if part1 && [AllDir::SE, AllDir::SW, AllDir::NE, AllDir::NW].contains(&line.direction) {
            continue;
        }
        let mut loc = line.start;
        *counts.entry(loc).or_default() += 1;
        while loc != line.end {
            loc = loc + line.direction.get_dir_true_vec();
            *counts.entry(loc).or_default() += 1;
        }
    }
    counts.values().filter(|c| **c > 1).count() as i64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1() {
        let a = "0,9 -> 5,9
8,0 -> 0,8
9,4 -> 3,4
2,2 -> 2,1
7,0 -> 7,4
6,4 -> 2,0
0,9 -> 2,9
3,4 -> 1,4
0,0 -> 8,8
5,5 -> 8,2";
        assert_eq!(read_contents(&a).0, 5);
    }

    #[test]
    fn part2() {
        let a = "0,9 -> 5,9
8,0 -> 0,8
9,4 -> 3,4
2,2 -> 2,1
7,0 -> 7,4
6,4 -> 2,0
0,9 -> 2,9
3,4 -> 1,4
0,0 -> 8,8
5,5 -> 8,2";
        assert_eq!(read_contents(&a).1, 12);
    }
}
