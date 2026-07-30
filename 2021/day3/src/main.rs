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
    let list = cont
        .lines()
        .map(|ln| {
            ln.chars()
                .map(|c| c.to_digit(2).unwrap())
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    let part1 = get_part1(&list);
    let part2 = get_part2(&list);
    (part1, part2)
}

fn get_part1(list: &[Vec<u32>]) -> i64 {
    let n = u32::try_from(list[0].len()).unwrap();
    let output = get_most_common_by_position(list);
    let tmp = output
        .iter()
        .map(std::string::ToString::to_string)
        .collect::<String>();
    let gamma_rate = i64::from_str_radix(&tmp, 2).unwrap();
    let epsilon_rate = 2_i64.pow(n) - 1 - gamma_rate;
    gamma_rate * epsilon_rate
}

fn get_most_common_by_position(list: &[Vec<u32>]) -> Vec<u32> {
    let m = list.len();
    let mut output = Vec::new();
    let n = list[0].len();
    for i in 0..n {
        let mut s = 0;
        for element in list {
            if element[i] == 1 {
                s += 1;
            }
        }
        if s * 2 >= m {
            output.push(1);
        } else {
            output.push(0);
        }
    }
    output
}

fn get_part2(list: &Vec<Vec<u32>>) -> i64 {
    let oxygen_generator = get_oxygen_generator(list);
    let co2_scrubber = get_co2_scrubber(list);
    co2_scrubber * oxygen_generator
}

fn get_oxygen_generator(list: &Vec<Vec<u32>>) -> i64 {
    let mut list = list.to_owned();
    let n = list[0].len();
    for i in 0..n {
        let most_common = get_most_common_by_position(&list);
        list.retain(|l| l[i] == most_common[i]);
        if list.len() == 1 {
            break;
        }
    }
    let tmp = list[0]
        .iter()
        .map(std::string::ToString::to_string)
        .collect::<String>();
    i64::from_str_radix(&tmp, 2).unwrap()
}

fn get_co2_scrubber(list: &Vec<Vec<u32>>) -> i64 {
    let mut list = list.to_owned();
    let n = list[0].len();
    for i in 0..n {
        let most_common = get_most_common_by_position(&list);
        list.retain(|l| l[i] != most_common[i]);
        if list.len() == 1 {
            break;
        }
    }
    let tmp = list[0]
        .iter()
        .map(std::string::ToString::to_string)
        .collect::<String>();
    i64::from_str_radix(&tmp, 2).unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1() {
        let a = "00100
11110
10110
10111
10101
01111
00111
11100
10000
11001
00010
01010";
        assert_eq!(read_contents(&a).0, 198);
    }

    #[test]
    fn part2() {
        let a = "00100
11110
10110
10111
10101
01111
00111
11100
10000
11001
00010
01010";
        assert_eq!(read_contents(&a).1, 230);
    }
}
