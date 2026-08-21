use clap::Parser;
use std::collections::BTreeMap;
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
}

fn read_contents(cont: &str) -> (i64, i64) {
    let mut boards = Vec::new();
    let mut row = Vec::new();
    let mut current = Vec::new();
    for ln in cont.lines() {
        if ln.is_empty() {
            if !current.is_empty() {
                boards.push(Board::new(&current));
            }
            current = Vec::new();
            continue;
        }
        if ln.contains(',') {
            row = ln.split(',').map(|c| c.parse::<i64>().unwrap()).collect();
        } else {
            current.push(
                ln.split_whitespace()
                    .map(|c| c.parse::<i64>().unwrap())
                    .collect(),
            );
        }
    }
    if !current.is_empty() {
        boards.push(Board::new(&current));
    }
    let part1 = get_part1(&row, &boards);
    let part2 = get_part2(&row, &boards);
    (part1, part2)
}

#[derive(Debug, Clone)]
struct Board {
    board: BTreeMap<i64, (usize, usize)>,
    hits: BTreeSet<(usize, usize)>,
}

impl Board {
    fn new(lines: &[Vec<i64>]) -> Self {
        let mut board = BTreeMap::new();
        for (y, row) in lines.iter().enumerate() {
            for (x, val) in row.iter().enumerate() {
                board.insert(*val, (x, y));
            }
        }
        Self {
            board,
            hits: BTreeSet::new(),
        }
    }

    fn get_unmarked_sum(&self) -> i64 {
        self.board
            .iter()
            .map(|(val, loc)| if self.hits.contains(loc) { 0 } else { *val })
            .sum()
    }

    fn add_hit(&mut self, val: i64) -> i64 {
        // Check if the board contains the value and add that to the hit list
        if let Some((x, y)) = self.board.get(&val) {
            self.hits.insert((*x, *y));
            // Check if we have a bingo. If so, return the score
            if (0..5).all(|i| self.hits.contains(&(i, *y))) {
                return self.get_unmarked_sum() * val;
            }
            if (0..5).all(|i| self.hits.contains(&(*x, i))) {
                return self.get_unmarked_sum() * val;
            }
        }
        0
    }
}

fn get_part1(row: &[i64], boards: &[Board]) -> i64 {
    let mut boards = boards.to_owned();
    for val in row {
        for board in boards.iter_mut() {
            let res = board.add_hit(*val);
            // In part1 we want the first board that gets a bingo
            if res > 0 {
                return res;
            }
        }
    }
    0
}

fn get_part2(row: &[i64], boards: &[Board]) -> i64 {
    let mut boards = boards.to_owned();
    let mut finished_boards = BTreeSet::new();
    let n = boards.len();
    for val in row {
        for (j, board) in boards.iter_mut().enumerate() {
            if finished_boards.contains(&j) {
                continue;
            }
            let res = board.add_hit(*val);
            if res > 0 {
                finished_boards.insert(j);
                if finished_boards.len() == n {
                    return res;
                }
            }
        }
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1and2() {
        let a = "7,4,9,5,11,17,23,2,0,14,21,24,10,16,13,6,15,25,12,22,18,20,8,19,3,26,1

22 13 17 11  0
 8  2 23  4 24
21  9 14 16  7
 6 10  3 18  5
 1 12 20 15 19

 3 15  0  2 22
 9 18 13 17  5
19  8  7 25 23
20 11 10 24  4
14 21 16 12  6

14 21 17 24  4
10 16 15  9 19
18  8 23 26 20
22 11 13  6  5
 2  0 12  3  7";
        assert_eq!(read_contents(&a).0, 4512);
        assert_eq!(read_contents(&a).1, 1924);
    }
}
