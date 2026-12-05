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
}

#[derive(Debug, Eq, PartialEq)]
enum Button {
    Add(i64),
    Multiply(i64),
    Divide(i64),
    Replace(String, String),
    Octal,
    Back,
}

impl Button {
    fn new(str: &str) -> Self {
        match str
            .trim()
            .strip_prefix('[')
            .unwrap()
            .strip_suffix(']')
            .unwrap()
        {
            "oct" => Self::Octal,
            "bksp" => Self::Back,
            s if s.contains("->") => {
                let (a, b) = s.split_once("->").unwrap();
                Self::Replace(a.to_string(), b.to_string())
            }
            s if s.contains('/') => Self::Divide(s[1..].parse::<i64>().unwrap()),
            s if s.contains('*') => Self::Multiply(s[1..].parse::<i64>().unwrap()),
            s => Self::Add(s.parse::<i64>().unwrap()),
        }
    }

    fn apply(&self, x: i64) -> i64 {
        match self {
            Self::Add(y) => format!("{x}{y}").parse::<i64>().unwrap(),
            Self::Multiply(y) => x * y,
            Self::Divide(y) => x / y,
            Self::Replace(a, b) => {
                let s = format!("{x}");
                s.replace(a, b).parse::<i64>().unwrap()
            }
            Self::Back => {
                let s = format!("{x}");
                if s.len() > 1 {
                    s[..(s.len() - 1)].parse::<i64>().unwrap()
                } else {
                    0
                }
            }
            Self::Octal => {
                let s = format!("{x:o}");
                s.parse::<i64>().unwrap()
            }
        }
    }
}

fn read_contents(cont: &str) -> (i64, i64) {
    let buttons = cont
        .lines()
        .next()
        .unwrap()
        .split_whitespace()
        .map(Button::new)
        .collect::<Vec<_>>();

    let part1 = get_part1(&buttons, 3);
    let part2 = get_part2(&buttons);
    (part1, part2)
}

fn get_part1(buttons: &[Button], max_ops: usize) -> i64 {
    let mut numbers = BTreeSet::new();
    numbers.insert(0);
    for _ in 0..max_ops {
        let mut new_numbers = BTreeSet::new();
        for path in numbers {
            for op in buttons {
                new_numbers.insert(op.apply(path));
            }
        }
        numbers = new_numbers;
    }
    println!("Found {} numbers", numbers.len());
    numbers.iter().sum()
}

fn get_part2(buttons: &[Button]) -> i64 {
    let mut numbers = BTreeSet::new();
    numbers.insert(0);
    loop {
        let mut found = false;
        let mut new_numbers = numbers.clone();
        for path in &numbers {
            for op in buttons {
                let y = op.apply(*path);
                if y < 10_000 && !new_numbers.contains(&y) {
                    new_numbers.insert(y);
                    found = true;
                }
            }
        }
        numbers = new_numbers;
        if !found {
            break;
        }
    }
    println!("Found {} numbers", numbers.len());
    numbers.iter().sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1() {
        let op_replace = Button::Replace('1'.to_string(), '9'.to_string());
        let op_back = Button::Back;
        assert_eq!(op_replace.apply(81), 89);
        assert_eq!(op_back.apply(81), 8);
        let a = "[9] [*9] [/2] [1->9] [oct] [bksp]";

        let ops = a.split_whitespace().map(Button::new).collect::<Vec<_>>();
        dbg!(&ops);

        assert_eq!(ops[2], Button::Divide(2));
        assert_eq!(ops[3], Button::Replace('1'.to_string(), '9'.to_string()));
        assert_eq!(ops[4], Button::Octal);

        assert_eq!(read_contents(&a).0, 4268);
    }

    #[test]
    fn part2() {
        let a = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        assert_eq!(read_contents(&a).1, 35332647);
    }
}
