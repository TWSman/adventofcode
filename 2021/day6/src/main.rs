use clap::Parser;
use memoize::memoize;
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
struct Fish {
    timer: usize,
}

#[allow(dead_code)]
impl Fish {
    fn new(timer: usize) -> Self {
        Self { timer }
    }

    fn evolve(&mut self) -> Option<usize> {
        if self.timer == 0 {
            // Timer goes, to zero,
            // Reset timer and produce a new fish
            self.timer = 6;
            return Some(8);
        }
        // Otherwise
        self.timer -= 1;
        None
    }
}

fn read_contents(cont: &str) -> (i64, i64) {
    let fishes = cont
        .lines()
        .next()
        .unwrap()
        .split(',')
        .map(|c| c.parse::<usize>().unwrap())
        .collect::<Vec<_>>();
    dbg!(&fishes.len());
    let part1 = get_answer(&fishes, 80);
    let part2 = get_answer(&fishes, 256);
    (part1, part2)
}

#[memoize]
fn get_descendants(timer: usize, days_left: usize) -> usize {
    if days_left <= timer {
        // Not enough time for reproduction
        return 1;
    }
    // Otherwise get the sum of future descendants from this fish and its next descendant
    let remaining_loops = days_left - timer - 1;
    get_descendants(6, remaining_loops) + get_descendants(8, remaining_loops)
}

#[allow(dead_code)]
fn get_simulation(list: &[usize], days: usize) -> i64 {
    // Simulate the full evolution
    let mut fishes = list.iter().map(|c| Fish::new(*c)).collect::<Vec<_>>();
    for i in 1..=days {
        let mut new_ones = Vec::new();
        for f in &mut fishes {
            let res = f.evolve();
            if let Some(v) = res {
                new_ones.push(v);
            }
        }
        for f in new_ones {
            fishes.push(Fish::new(f));
        }
        dbg!(&i, &fishes);
    }
    fishes.len() as i64
}

fn get_answer(fishes: &[usize], days: usize) -> i64 {
    fishes
        .iter()
        .map(|c| get_descendants(*c, days) as i64)
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn descendants() {
        // 0: 5
        // 1: 4
        // 2: 3
        // 3: 2
        // 4: 1
        // 5: 0
        // 6: 6,8
        // 7: 5,7
        // 8: 4,6
        // 9: 3,5
        // 10: 2,4
        // 11: 1,3
        // 12: 0,2
        // 13: 6,1,8
        // 14: 5,0,7
        // 15: 4,6,6,8
        assert_eq!(get_descendants(8, 8), 1);
        assert_eq!(get_descendants(8, 1), 1);

        assert_eq!(get_simulation(&[5], 3), 1);
        assert_eq!(get_descendants(5, 3), 1);

        assert_eq!(get_simulation(&[5], 4), 1);
        assert_eq!(get_descendants(5, 4), 1);

        assert_eq!(get_simulation(&[5], 5), 1);
        assert_eq!(get_descendants(5, 5), 1);

        assert_eq!(get_simulation(&[5], 6), 2);
        assert_eq!(get_descendants(5, 6), 2);

        assert_eq!(get_simulation(&[5], 7), 2);
        assert_eq!(get_descendants(5, 7), 2);

        assert_eq!(get_simulation(&[5], 11), 2);
        assert_eq!(get_descendants(5, 11), 2);

        assert_eq!(get_simulation(&[5], 12), 2);
        assert_eq!(get_descendants(5, 12), 2);

        assert_eq!(get_simulation(&[5], 13), 3);
        assert_eq!(get_descendants(5, 13), 3);

        assert_eq!(get_simulation(&[5], 14), 3);
        assert_eq!(get_descendants(5, 14), 3);

        assert_eq!(get_simulation(&[5], 15), 4);
        assert_eq!(get_descendants(5, 15), 4);
    }

    #[test]
    fn part1() {
        let a = "3,4,3,1,2";
        assert_eq!(read_contents(&a).0, 5934);
    }

    #[test]
    fn part2() {
        let a = "3,4,3,1,2";
        assert_eq!(read_contents(&a).1, 26984457539);
    }
}
