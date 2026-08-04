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

#[derive(Debug, Eq, PartialEq, Ord, PartialOrd, Clone, Copy)]
enum Seg {
    A, // Top
    B, // Top left
    C, // Top right
    D, // Middle
    E, // Bottom left
    F, // Bottom Right
    G, // Bottom
}

#[derive(Debug, Eq, PartialEq, Ord, PartialOrd, Clone, Copy)]
enum Signal {
    A,
    B,
    C,
    D,
    E,
    F,
    G,
}

impl Signal {
    fn new(c: char) -> Self {
        match c {
            'a' => Self::A,
            'b' => Self::B,
            'c' => Self::C,
            'd' => Self::D,
            'e' => Self::E,
            'f' => Self::F,
            'g' => Self::G,
            _ => panic!("Unknown character {c}"),
        }
    }
}

fn get_segments_for_digit(digit: i64) -> Vec<Seg> {
    match digit {
        0 => vec![Seg::A, Seg::B, Seg::C, Seg::E, Seg::F, Seg::G], // 6
        1 => vec![Seg::C, Seg::F],                                 // 2
        2 => vec![Seg::A, Seg::C, Seg::D, Seg::E, Seg::G],         // 5
        3 => vec![Seg::A, Seg::C, Seg::D, Seg::F, Seg::G],         // 5
        4 => vec![Seg::B, Seg::C, Seg::D, Seg::F],                 // 4
        5 => vec![Seg::A, Seg::B, Seg::D, Seg::F, Seg::G],         // 5
        6 => vec![Seg::A, Seg::B, Seg::D, Seg::E, Seg::F, Seg::G], // 6
        7 => vec![Seg::A, Seg::C, Seg::F],                         // 3
        8 => vec![Seg::A, Seg::B, Seg::C, Seg::D, Seg::E, Seg::F, Seg::G], // 7
        9 => vec![Seg::A, Seg::B, Seg::C, Seg::D, Seg::F, Seg::G], // 6
        _ => panic!(),
    }
}

fn get_digit_from_segments(segs: Vec<Seg>) -> i64 {
    // Convert segment pattern to digit
    for digit in 0..=9 {
        if get_segments_for_digit(digit) == segs {
            return digit;
        }
    }
    panic!();
}

impl Seg {
    fn get_patterns(&self) -> Vec<usize> {
        // Get signal length pattern for this segment. Pattern will be sorted from smallest to
        // largest
        // For example Segment E appears in signal sets that have lengths
        // 5 (digit 2),
        // 6, (digit 0),
        // 6, (digits 6),
        // and 7 (digit 8),
        //
        match self {
            Seg::A => vec![3, 5, 5, 5, 6, 6, 6, 7],
            Seg::B => vec![4, 5, 6, 6, 6, 7],
            Seg::C => vec![2, 3, 4, 5, 5, 6, 6, 7],
            Seg::D => vec![4, 5, 5, 5, 6, 6, 7],
            Seg::E => vec![5, 6, 6, 7],
            Seg::F => vec![2, 3, 4, 5, 5, 6, 6, 6, 7],
            Seg::G => vec![5, 5, 5, 6, 6, 6, 7],
        }
    }

    fn match_pattern(vec: Vec<usize>) -> Self {
        for seg in [Seg::A, Seg::B, Seg::C, Seg::D, Seg::E, Seg::F, Seg::G] {
            if seg.get_patterns() == vec {
                return seg;
            }
        }
        panic!();
    }
}

#[derive(Debug, Clone)]
struct Entry {
    signals: Vec<Vec<Signal>>,
    output: Vec<Vec<Signal>>,
    mapping: BTreeMap<Signal, Seg>,
    corrected_output: Vec<i64>,
}

impl Entry {
    fn new(ln: &str) -> Self {
        let (input, output) = ln.split_once('|').unwrap();
        let inputs = input
            .split_whitespace()
            .map(|l| l.chars().map(Signal::new).collect::<Vec<Signal>>())
            .collect::<Vec<_>>();
        let outputs = output
            .split_whitespace()
            .map(|l| l.chars().map(Signal::new).collect::<Vec<Signal>>())
            .collect::<Vec<_>>();
        let mut entry = Self {
            signals: inputs,
            output: outputs,
            mapping: BTreeMap::new(),
            corrected_output: Vec::new(),
        };
        entry.get_output();
        entry
    }

    fn get_output(&mut self) {
        // Calculate mapping and correct output
        self.get_mapping();
        let mut correct_output = Vec::new();
        for o in self.output.iter() {
            let mut segments = o
                .iter()
                .map(|signal| *self.mapping.get(signal).unwrap())
                .collect::<Vec<_>>();
            segments.sort();
            let digit = get_digit_from_segments(segments);
            correct_output.push(digit);
        }
        self.corrected_output = correct_output;
    }

    fn get_part1(&self) -> i64 {
        // Check that the output has been calculated
        // and that the output has 4 digits
        assert_eq!(self.output.len(), 4);
        let mut answer = 0;
        for digit in &self.corrected_output {
            if [1, 4, 7, 8].contains(digit) {
                answer += 1;
            }
        }
        answer
    }

    fn get_part2(&self) -> i64 {
        assert_eq!(self.output.len(), 4);
        let mut answer = 0;
        for (i, digit) in self.corrected_output.iter().enumerate() {
            answer += digit * 10_i64.pow(3 - i as u32);
        }
        answer
    }

    fn get_mapping(&mut self) {
        // Generate the mapping
        for signal in [
            Signal::A,
            Signal::B,
            Signal::C,
            Signal::D,
            Signal::E,
            Signal::F,
            Signal::G,
        ] {
            // Check in what kind of segment sets this signal appears
            // Each signal should have a unique list of segment sets
            let mut vec = Vec::new();
            for input in &self.signals {
                if input.contains(&signal) {
                    vec.push(input.len());
                }
            }
            vec.sort();
            let segment = Seg::match_pattern(vec);
            self.mapping.insert(signal, segment);
        }
    }
}

fn read_contents(cont: &str) -> (i64, i64) {
    let entries = cont.lines().map(Entry::new).collect::<Vec<_>>();
    let part1 = entries.iter().map(|e| e.get_part1()).sum();
    let part2 = entries.iter().map(|e| e.get_part2()).sum();
    (part1, part2)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn part1() {
        let a =
            "be cfbegad cbdgef fgaecd cgeb fdcge agebfd fecdb fabcd edb | fdgacbe cefdb cefbgd gcbe
edbfga begcd cbg gc gcadebf fbgde acbgfd abcde gfcbed gfec | fcgedb cgb dgebacf gc
fgaebd cg bdaec gdafb agbcfd gdcbef bgcad gfac gcb cdgabef | cg cg fdcagb cbg
fbegcd cbd adcefb dageb afcb bc aefdc ecdab fgdeca fcdbega | efabcd cedba gadfec cb
aecbfdg fbg gf bafeg dbefa fcge gcbea fcaegb dgceab fcbdga | gecf egdcabf bgf bfgea
fgeab ca afcebg bdacfeg cfaedg gcfdb baec bfadeg bafgc acf | gebdcfa ecba ca fadegcb
dbcfg fgd bdegcaf fgec aegbdf ecdfab fbedc dacgb gdcebf gf | cefg dcbef fcge gbcadfe
bdfegc cbegaf gecbf dfcage bdacg ed bedf ced adcbefg gebcd | ed bcgafe cdgba cbgef
egadfb cdbfeg cegd fecab cgb gbdefca cg fgcdab egfdb bfceg | gbdfcae bgc cg cgb
gcafb gcf dcaebfg ecagb gf abcdeg gaef cafbge fdbac fegbdc | fgae cfgab fg bagce";
        assert_eq!(read_contents(&a).0, 26);
    }

    #[test]
    fn part2() {
        let a =
            "be cfbegad cbdgef fgaecd cgeb fdcge agebfd fecdb fabcd edb | fdgacbe cefdb cefbgd gcbe
edbfga begcd cbg gc gcadebf fbgde acbgfd abcde gfcbed gfec | fcgedb cgb dgebacf gc
fgaebd cg bdaec gdafb agbcfd gdcbef bgcad gfac gcb cdgabef | cg cg fdcagb cbg
fbegcd cbd adcefb dageb afcb bc aefdc ecdab fgdeca fcdbega | efabcd cedba gadfec cb
aecbfdg fbg gf bafeg dbefa fcge gcbea fcaegb dgceab fcbdga | gecf egdcabf bgf bfgea
fgeab ca afcebg bdacfeg cfaedg gcfdb baec bfadeg bafgc acf | gebdcfa ecba ca fadegcb
dbcfg fgd bdegcaf fgec aegbdf ecdfab fbedc dacgb gdcebf gf | cefg dcbef fcge gbcadfe
bdfegc cbegaf gecbf dfcage bdacg ed bedf ced adcbefg gebcd | ed bcgafe cdgba cbgef
egadfb cdbfeg cegd fecab cgb gbdefca cg fgcdab egfdb bfceg | gbdfcae bgc cg cgb
gcafb gcf dcaebfg ecagb gf abcdeg gaef cafbge fdbac fegbdc | fgae cfgab fg bagce";
        assert_eq!(read_contents(&a).1, 61229);
    }
}
