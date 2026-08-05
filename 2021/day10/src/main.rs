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
    println!("Execution lasted {:.2?}", elapsed);
}

fn read_contents(cont: &str) -> (i64, i64) {
    let lines = cont.lines().collect::<Vec<_>>();
    let part1 = lines.iter().map(|ln| find_corrupted(ln)).sum();

    let incomplete_lines = lines
        .iter()
        .filter(|ln| find_corrupted(ln) == 0)
        .copied()
        .collect::<Vec<_>>();
    let part2 = get_part2(&incomplete_lines);
    (part1, part2)
}

fn find_corrupted(line: &str) -> i64 {
    let mut line = line.to_owned();
    // Remove all proper groups
    loop {
        let tmp = line
            .replace("[]", "")
            .replace("()", "")
            .replace("{}", "")
            .replace("<>", "");
        if tmp == line {
            // If no changes were made, the process is complete
            break;
        }
        line = tmp;
    }
    // If there remains any closing characters, this line is corrupted
    // The first closing character defines the syntax error score
    match line.chars().find(|c| [']', '}', '>', ')'].contains(c)) {
        None => 0,
        Some(')') => 3,
        Some(']') => 57,
        Some('}') => 1197,
        Some('>') => 25137,
        _ => panic!(),
    }
}

fn auto_complete(line: &str) -> i64 {
    let mut line = line.to_owned();
    // Remove all proper groups
    loop {
        let tmp = line
            .replace("[]", "")
            .replace("()", "")
            .replace("{}", "")
            .replace("<>", "");
        if tmp == line {
            break;
        }
        line = tmp;
    }
    // What remains is a series of opening characters without closing characters
    // Closing characters get added in reverse order (First added closing character should match the
    // last opening character)
    let mut score = 0; // Only need to keep track of the score

    for c in line.chars().rev() {
        score *= 5;
        match c {
            '(' => {
                score += 1;
            }
            '[' => {
                score += 2;
            }
            '{' => {
                score += 3;
            }
            '<' => {
                score += 4;
            }
            _ => panic!("There should be only opening characters"),
        }
    }
    score
}

fn get_part2(lines: &[&str]) -> i64 {
    let mut scores = lines.iter().map(|ln| auto_complete(ln)).collect::<Vec<_>>();
    scores.sort();
    let n = scores.len();
    scores[n / 2]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn part1() {
        let a = "[({(<(())[]>[[{[]{<()<>>
[(()[<>])]({[<{<<[]>>(
{([(<{}[<>[]}>{[]{[(<()>
(((({<>}<{<{<>}{[]{[]{}
[[<[([]))<([[{}[[()]]]
[{[{({}]{}}([{[{{{}}([]
{<[[]]>}<{[{[{[]{()[[[]
[<(<(<(<{}))><([]([]()
<{([([[(<>()){}]>(<<{{
<{([{{}}[<[[[<>{}]]]>[]]";
        assert_eq!(read_contents(&a).0, 26397);
    }

    #[test]
    fn part2() {
        assert_eq!(auto_complete("[(()[<>])]({[<{<<[]>>("), 5566);
        assert_eq!(auto_complete("(((({<>}<{<{<>}{[]{[]{}"), 1480781);
        let a = "[({(<(())[]>[[{[]{<()<>>
[(()[<>])]({[<{<<[]>>(
{([(<{}[<>[]}>{[]{[(<()>
(((({<>}<{<{<>}{[]{[]{}
[[<[([]))<([[{}[[()]]]
[{[{({}]{}}([{[{{{}}([]
{<[[]]>}<{[{[{[]{()[[[]
[<(<(<(<{}))><([]([]()
<{([([[(<>()){}]>(<<{{
<{([{{}}[<[[[<>{}]]]>[]]";
        assert_eq!(read_contents(&a).1, 288957);
    }
}
