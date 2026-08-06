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
    println!("Execution lasted {:.2?}", elapsed);
}

fn read_contents(cont: &str) -> (i64, i64) {
    let line = cont.lines().next().unwrap().chars().collect::<Vec<char>>();
    let mut rules = Rules::new();
    for ln in cont.lines().skip(2) {
        let chars = ln.chars().collect::<Vec<_>>();
        let start = (chars[0], chars[1]);
        let target = chars[6];
        rules.add_rule(start, target);
    }
    let part1_full = get_full(10, &line, &rules);
    let part1 = get_part2(10, &line, &mut rules);
    assert_eq!(part1_full, part1);
    let part2 = get_part2(40, &line, &mut rules);
    (part1, part2)
}

fn get_full(rounds: usize, line: &[char], rules: &Rules) -> i64 {
    println!("{:?}", line);
    let mut line = line.to_owned();
    for i in 0..rounds {
        dbg!(&i);
        let mut new_line = Vec::new();
        for slice in line.windows(2) {
            let (a, b) = (slice[0], slice[1]);
            if new_line.is_empty() {
                new_line.push(a);
            }
            match rules.rules.get(&(a, b)) {
                None => {
                    new_line.push(b);
                    panic!();
                }
                Some(target) => {
                    new_line.push(*target);
                    new_line.push(b);
                }
            }
        }
        line = new_line;
        if line.len() < 20 {
            println!("{:?}", line);
        } else {
            dbg!(&line.len());
        }
    }
    analyze_counts(&line)
}

fn analyze_counts(line: &[char]) -> i64 {
    let mut counts: BTreeMap<char, usize> = BTreeMap::new();
    for c in line {
        *counts.entry(*c).or_default() += 1;
    }
    let max_count = counts.values().max().unwrap();
    let min_count = counts.values().min().unwrap();
    (max_count - min_count) as i64
}

struct Rules {
    rules: BTreeMap<(char, char), char>,
    memory: BTreeMap<((char, char), usize), BTreeMap<char, usize>>,
}

impl Rules {
    fn new() -> Self {
        Self {
            rules: BTreeMap::new(),
            memory: BTreeMap::new(),
        }
    }

    fn add_rule(&mut self, pair: (char, char), target: char) {
        self.rules.insert(pair, target);
    }

    fn get_counts(&mut self, steps: usize, pair: (char, char)) -> BTreeMap<char, usize> {
        if steps == 0 {
            let mut counts = BTreeMap::new();
            counts.insert(pair.0, 1);
            *counts.entry(pair.1).or_default() += 1;
            return counts;
        }
        match self.memory.get(&(pair, steps)) {
            Some(counts) => counts.clone(),
            None => {
                let mut counts: BTreeMap<char, usize> = BTreeMap::new();
                let t = *self.rules.get(&pair).unwrap();
                for (c, count) in self.get_counts(steps - 1, (pair.0, t)).clone() {
                    *counts.entry(c).or_default() += count;
                }
                for (c, count) in self.get_counts(steps - 1, (t, pair.1)).clone() {
                    *counts.entry(c).or_default() += count;
                }
                // At this point target has been double counted
                // Since its part of both counts1 and counts2
                *counts.entry(t).or_default() -= 1;
                self.memory.insert((pair, steps), counts.clone());
                counts
            }
        }
    }
}

fn get_part2(steps: usize, line: &[char], rules: &mut Rules) -> i64 {
    let pairs = line.windows(2).collect::<Vec<_>>();
    let mut counts: BTreeMap<char, usize> = BTreeMap::new();
    counts.insert(pairs[0][0], 1);
    for pair in pairs {
        for (c, count) in rules.get_counts(steps, (pair[0], pair[1])) {
            *counts.entry(c).or_default() += count;
        }
        // First element of the pair has already been included in the full count
        // Either in the previous iteration or at the start
        // Need to subtract 1 to avoid double counting
        *counts.entry(pair[0]).or_default() -= 1;
    }
    let max_count = counts.values().max().unwrap();
    let min_count = counts.values().min().unwrap();
    (max_count - min_count) as i64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts() {
        let mut rules = Rules::new();
        rules.add_rule(('B', 'B'), 'N');
        rules.add_rule(('B', 'C'), 'B');
        rules.add_rule(('B', 'H'), 'H');
        rules.add_rule(('B', 'N'), 'B');
        rules.add_rule(('C', 'B'), 'H');
        rules.add_rule(('C', 'C'), 'N');
        rules.add_rule(('C', 'H'), 'B');
        rules.add_rule(('C', 'N'), 'C');
        rules.add_rule(('H', 'B'), 'C');
        rules.add_rule(('H', 'C'), 'B');
        rules.add_rule(('H', 'H'), 'N');
        rules.add_rule(('H', 'N'), 'C');
        rules.add_rule(('N', 'B'), 'B');
        rules.add_rule(('N', 'C'), 'B');
        rules.add_rule(('N', 'H'), 'C');
        rules.add_rule(('N', 'N'), 'C');
        // NN  goes to
        // NCN which goes to
        // NBCCN which goes to
        // NBBBCNCCN

        let tmp = rules.get_counts(0, ('N', 'N'));
        assert_eq!(tmp.len(), 1);
        assert_eq!(tmp.get(&'N'), Some(&2));

        let tmp = rules.get_counts(1, ('N', 'N'));
        assert_eq!(tmp.len(), 2);
        assert_eq!(tmp.get(&'N'), Some(&2));
        assert_eq!(tmp.get(&'C'), Some(&1));

        let tmp = rules.get_counts(2, ('N', 'N'));
        assert_eq!(tmp.len(), 3);
        assert_eq!(tmp.get(&'N'), Some(&2));
        assert_eq!(tmp.get(&'C'), Some(&2));
        assert_eq!(tmp.get(&'B'), Some(&1));

        let tmp = rules.get_counts(3, ('N', 'N'));
        assert_eq!(tmp.len(), 3);
        assert_eq!(tmp.get(&'N'), Some(&3));
        assert_eq!(tmp.get(&'C'), Some(&3));
        assert_eq!(tmp.get(&'B'), Some(&3));

        let tmp = rules.get_counts(0, ('N', 'C'));
        assert_eq!(tmp.len(), 2);
        assert_eq!(tmp.get(&'C'), Some(&1));
        assert_eq!(tmp.get(&'N'), Some(&1));

        let tmp = rules.get_counts(1, ('N', 'C'));
        assert_eq!(tmp.len(), 3);
        assert_eq!(tmp.get(&'N'), Some(&1));
        assert_eq!(tmp.get(&'B'), Some(&1));
        assert_eq!(tmp.get(&'C'), Some(&1));
    }

    #[test]
    fn part1() {
        let a = "NNCB

CH -> B
HH -> N
CB -> H
NH -> C
HB -> C
HC -> B
HN -> C
NN -> C
BH -> H
NC -> B
NB -> B
BN -> B
BB -> N
BC -> B
CC -> N
CN -> C";
        assert_eq!(read_contents(&a).0, 1588);
    }

    #[test]
    fn part2() {
        let a = "NNCB

BB -> N
BC -> B
BH -> H
BN -> B
CB -> H
CC -> N
CH -> B
CN -> C
HB -> C
HC -> B
HH -> N
HN -> C
NB -> B
NC -> B
NH -> C
NN -> C";
        assert_eq!(read_contents(&a).1, 2188189693529);
    }
}
