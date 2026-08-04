use clap::Parser;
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
    let crabs = cont
        .lines()
        .next()
        .unwrap()
        .split(',')
        .map(|c| c.parse::<i64>().unwrap())
        .collect::<Vec<_>>();
    let max_val = *crabs.iter().max().unwrap();
    let min_val = *crabs.iter().min().unwrap();

    let part1 = (min_val..max_val)
        .map(|i| crabs.iter().map(|c| (c - i).abs()).sum::<i64>())
        .min()
        .unwrap();

    // Fuel costs in part2 are triangle numbers
    let part2 = (min_val..max_val)
        .map(|i| {
            crabs
                .iter()
                .map(|c| triangle_number((c - i).abs()))
                .sum::<i64>()
        })
        .min()
        .unwrap();
    (part1, part2)
}

fn triangle_number(n: i64) -> i64 {
    // Calculate nth triangle number,
    // i.e. 1+2+3+...+n
    n * (n + 1) / 2
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn part1() {
        let a = "16,1,2,0,4,2,7,1,2,14";
        assert_eq!(read_contents(&a).0, 37);
    }

    #[test]
    fn triangle() {
        assert_eq!(triangle_number(1), 1);
        assert_eq!(triangle_number(2), 3);
        assert_eq!(triangle_number(3), 6);
        assert_eq!(triangle_number(4), 10);
        assert_eq!(triangle_number(5), 15);
        assert_eq!(triangle_number(6), 21);
        assert_eq!(triangle_number(7), 28);
    }

    #[test]
    fn part2() {
        let a = "16,1,2,0,4,2,7,1,2,14";
        assert_eq!(read_contents(&a).1, 168);
    }
}
