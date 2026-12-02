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
    let mut waypoints = cont
        .lines()
        .next()
        .unwrap()
        .chars()
        .map(get_ind)
        .collect::<Vec<_>>();
    waypoints.insert(0, 6); // Start from red
    let part1 = get_part1(&waypoints);
    let part2 = get_part2(&waypoints);
    (part1, part2)
}

fn get_ind(c: char) -> i64 {
    match c {
        'o' => 1, // orange
        'y' => 2, // yellow
        'g' => 3, // green
        'b' => 4, // blue
        'v' => 5, // violet
        'r' => 6, // red
        _ => panic!("Unknown character"),
    }
}

fn get_part1(list: &[i64]) -> i64 {
    // Going to the same index should give distance 6,
    // Going to the next index should give distance 5,
    // And so on ...
    list.windows(2).map(|w| ((w[1] - w[0]) + 5) % 6 + 1).sum()
}

fn get_part2(list: &[i64]) -> i64 {
    // Biggest distance (6) can always be reached by going to the same color waypoint if possible
    // Otherwise choose the next furthest (at distance 5,4,3...)
    // Thus we need to sort the list in descending order
    // This way equal indices will be next to each other
    let mut list = list.to_owned();
    list.sort_by_key(|&a| std::cmp::Reverse(a));
    get_part1(&list)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1() {
        assert_eq!(read_contents(&"roygbv").0, 11);
        assert_eq!(read_contents(&"vbgyor").0, 30);
        assert_eq!(read_contents(&"vvvvvv").0, 35);
        assert_eq!(read_contents(&"obbvb").0, 16);
    }

    #[test]
    fn part2() {
        assert_eq!(read_contents(&"rybryb").1, 32);
        assert_eq!(read_contents(&"vrvbvg").1, 33);
        assert_eq!(read_contents(&"groovyyoyo").1, 55);
        assert_eq!(read_contents(&"roygbvroygbvroygbv").1, 103);
    }
}
