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

#[derive(Debug)]
struct Password {
    seed: Vec<char>,
    l: usize,
}

impl Password {
    fn new(s: &str) -> Self {
        Self {
            seed: s.chars().collect::<Vec<_>>(),
            l: s.len(),
        }
    }

    // After step i the password should have l + (i * (i+1) / 2 characters
    // Thus character at index I = l + (i * (i+1)) / 2 was filled at step i
    // Thus I -l = i * (i +1) / 2
    // 2 * (I-l) = i**2 + i
    // i ** 2 + i - 2 * (I-l) = 0
    // a = 1
    // b = 1
    // c = -2 *(I-l)
    fn get_index(&self, i: usize) -> char {
        if i <= self.l {
            return self.seed[i - 1];
        }
        let step = ((1 + 8 * (i - 1 - self.l)).isqrt() - 1) / 2 + 1;
        println!("Index {i} was added in step {step}");
        let length = self.l + (step * (step + 1)) / 2;
        println!(
            "Indices {} - {} were added in step {} from indices {} - {}",
            length - step + 1,
            length,
            step,
            step,
            step + step - 1,
        );
        // The is reverted when copying
        let start_ind = length - step;
        let this_ind = i - start_ind;

        // Thus if we want to find the character thas was x steps after index 'start_ind'
        // We need to go x steps back from index 'end_orig'
        let end_orig = step + step - 1;

        println!("Index {i} came from index {}", end_orig - this_ind + 1);
        self.get_index(end_orig - this_ind + 1)
    }
}

fn read_contents(cont: &str) -> (String, String) {
    let mut seed: String = String::new();
    let mut start = 0;
    let mut length = 0;
    for line in cont.lines() {
        let (a, b) = line.split_once(':').unwrap();
        match a {
            "Seed" => {
                seed = b.trim().to_string();
            }
            "Password start" => {
                start = b.trim().parse::<usize>().unwrap();
            }
            "Password length" => {
                length = b.trim().parse::<usize>().unwrap();
            }
            _ => panic!("Unknown string {a}"),
        }
    }
    let part1 = get_part1(&seed, start, length);
    let part2 = get_part2(&seed, start, length);
    (part1, part2)
}

fn find_password_smart(seed: &str, start: usize, length: usize) -> String {
    let password = Password::new(seed);
    let mut out = String::new();
    for i in start..start + length {
        out.push(password.get_index(i));
    }
    out
}

#[allow(dead_code)]
fn find_password_brute(seed: &str, start: usize, length: usize) -> String {
    // Brute force method to generate the full password
    let mut password = seed.to_string();
    let mut step = 1;
    loop {
        if password.len() >= start + length {
            break;
        }
        let dup = password[step - 1..step + step - 1].to_string();
        dbg!(&dup);
        for c in dup.chars().rev() {
            password.push(c);
        }
        println!("{:03} {password}", password.len());
        println!(
            "Indices {} - {} were added in step {} from indices {} - {}",
            password.len() - dup.len() + 1,
            password.len(),
            step,
            step,
            step + step - 1,
        );
        // After step i the password should have l + (s * (s+1) / 2 characters
        assert_eq!(password.len(), seed.len() + (step * (step + 1)) / 2);
        step += 1;
    }
    password[start - 1..start + length - 1].to_string()
}

fn get_part1(seed: &str, start: usize, length: usize) -> String {
    find_password_smart(seed, start, length)
}

fn get_part2(seed: &str, start: usize, length: usize) -> String {
    find_password_smart(seed, start + 100_000_000_000_000, length)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1() {
        let a = "Seed: abcde
Password start: 60
Password length: 8";
        assert_eq!(read_contents(&a).0, "dceacbed");
    }

    #[test]
    fn part2() {
        let a = "Seed: abcde
Password start: 60
Password length: 8";
        assert_eq!(read_contents(&a).1, "edebcaac");
    }
}
