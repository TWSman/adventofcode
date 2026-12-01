use clap::Parser;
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

fn read_contents(cont: &str) -> (i64, i64) {
    let list = cont
        .lines()
        .map(|c| c.parse::<i64>().unwrap())
        .collect::<Vec<_>>();
    let mut counts: BTreeMap<i64, usize> = BTreeMap::new();
    for a in list.iter() {
        *counts.entry(*a).or_default() += 1;
    }
    let mut vec = Vec::from_iter(counts);

    // Order the list by counts
    vec.sort_by_key(|&a| std::cmp::Reverse(a.1));

    // Part1 is the product of the three numbers with the highest counts
    let part1 = vec[0].0 * vec[1].0 * vec[2].0;

    vec.reverse(); // Reverse list to get the lowest counts

    // Part2 is the product of the three numbers with the lowest counts
    let part2 = vec[0].0 * vec[1].0 * vec[2].0;

    (part1, part2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part12() {
        let a = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";
        assert_eq!(read_contents(&a), (186276, 193050));
    }
}
