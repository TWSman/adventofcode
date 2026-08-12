use clap::Parser;
use std::fmt;
use std::fmt::Display;
use std::fs;
use std::ops::Add;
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

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
enum Token {
    Open,
    Close,
    Number(u32),
}

impl Token {
    fn sum(&self, other: &Self) -> Self {
        match (self, other) {
            (Token::Number(a), Token::Number(b)) => Token::Number(a + b),
            _ => panic!(),
        }
    }

    fn mag(&self, other: &Self) -> Self {
        match (self, other) {
            (Token::Number(a), Token::Number(b)) => Token::Number(3 * a + 2 * b),
            _ => panic!(),
        }
    }
}

fn to_elements(ln: &str) -> Vec<Token> {
    // Convert string to a list of tokens
    // This assumes that all numbers are single digit
    ln.chars()
        .filter_map(|c| match c {
            '[' => Some(Token::Open),
            ']' => Some(Token::Close),
            ',' => None,
            c => Some(Token::Number(c.to_digit(10).unwrap())),
        })
        .collect::<Vec<_>>()
}

#[derive(Debug, Clone)]
struct SnailFishNumber {
    list: Vec<Token>,
}

impl Add for SnailFishNumber {
    type Output = SnailFishNumber;

    fn add(self, rhs: SnailFishNumber) -> SnailFishNumber {
        let summed_list = [
            vec![Token::Open],
            self.list.clone(),
            rhs.list.clone(),
            vec![Token::Close],
        ]
        .concat();
        let out = SnailFishNumber { list: summed_list };
        out.reduce()
    }
}

impl Display for SnailFishNumber {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let mut prev = None;
        for elem in &self.list {
            match elem {
                Token::Open => {
                    if matches!(prev, Some(Token::Number(_)) | Some(Token::Close)) {
                        let _ = write!(f, ",");
                    }
                    let _ = write!(f, "[");
                }
                Token::Close => {
                    let _ = write!(f, "]");
                }
                Token::Number(v) => {
                    if matches!(prev, Some(Token::Number(_)) | Some(Token::Close)) {
                        let _ = write!(f, ",");
                    }
                    let _ = write!(f, "{}", v);
                }
            }
            prev = Some(*elem);
        }
        Ok(())
    }
}

impl SnailFishNumber {
    fn new(ln: &str) -> Self {
        Self {
            list: to_elements(ln),
        }
    }

    fn get_magnitude(&self) -> i64 {
        let mut tmp = self.list.clone();
        while let Some((i_close, _)) = tmp
            .iter()
            .enumerate()
            .find(|(_i, elem)| **elem == Token::Close)
        {
            let left = tmp[i_close - 2];
            let right = tmp[i_close - 1];
            let mag = left.mag(&right);
            tmp = [&tmp[..(i_close - 3)], &[mag], &tmp[(i_close + 1)..]].concat();
        }
        assert_eq!(tmp.len(), 1);
        match tmp.first() {
            Some(Token::Number(a)) => (*a).into(),
            _ => panic!(),
        }
    }

    fn reduce(&self) -> Self {
        let mut output = self.clone();
        loop {
            let mut level = 0;
            let mut split_i = 0;
            let mut changes = false;
            let mut tmp = output.list.clone();
            let mut aggregator = Vec::new();
            // First check if any pair is too deeply nested
            for (i, elem) in output.list.iter().enumerate() {
                match elem {
                    Token::Open => {
                        level += 1;
                        aggregator = Vec::new();
                    }
                    Token::Close => {
                        if level > 4 {
                            split_i = i + 1;
                            changes = true;
                            break;
                        }
                        level -= 1;
                    }
                    elem => {
                        aggregator.push(*elem);
                    }
                }
            }
            if level > 4 {
                assert_eq!(aggregator.len(), 2);
                let i0 = split_i - aggregator.len() - 2;
                let left = aggregator[0];
                let right = aggregator[1];
                // Right number is added to the next Regular number
                if let Some((i, next_number)) = &output
                    .list
                    .iter()
                    .enumerate()
                    .skip(split_i)
                    .find(|(_i, elem)| matches!(elem, Token::Number(_)))
                {
                    let sum = right.sum(next_number);
                    tmp[*i] = sum;
                }
                // Left number is added to the previous Regular number
                if let Some((i, prev_number)) = &output
                    .list
                    .iter()
                    .enumerate()
                    .take(i0)
                    .filter(|(_i, elem)| matches!(elem, Token::Number(_)))
                    .next_back()
                {
                    let sum = left.sum(prev_number);
                    tmp[*i] = sum;
                }
                tmp = [&tmp[..i0], &[Token::Number(0)], &tmp[split_i..]].concat();
                output.list = tmp;
            } else {
                // No deeply nested pairs were found
                // Check if there are any regular numbers that are larger than 9
                if let Some((i, number)) = output
                    .list
                    .iter()
                    .enumerate()
                    .find(|v| matches!(v, (_,Token::Number(v)) if *v > 9))
                {
                    match number {
                        Token::Number(v) => {
                            let a = Token::Number(v / 2);
                            let b = Token::Number(v.div_ceil(2));
                            let new_pair = vec![Token::Open, a, b, Token::Close];
                            output.list = [&tmp[..i], &new_pair, &tmp[i + 1..]].concat();
                            changes = true;
                        }
                        _ => panic!(),
                    }
                }
            }
            if !changes {
                // No changes were made. This number is fully reduced
                break;
            }
        }
        output
    }
}

fn read_contents(cont: &str) -> (i64, i64) {
    let numbers = cont.lines().map(SnailFishNumber::new).collect::<Vec<_>>();
    let part1 = get_part1(&numbers);
    let part2 = get_part2(&numbers);
    (part1, part2)
}

fn get_part1(lines: &[SnailFishNumber]) -> i64 {
    // Part1: Sum all the Snailfish numbers and get the magnitude
    let mut agg = lines[0].clone();
    for ll in lines.iter().skip(1) {
        agg = agg + ll.clone();
    }
    println!("Summed: {}", agg);
    agg.get_magnitude()
}

fn get_part2(lines: &[SnailFishNumber]) -> i64 {
    // Find the highest magnitude that can be found by summing to Snailfish numbers from the list
    // Snailfish number sums are not commutative
    // Thus we need to check every ordered pair
    let mut max = 0;
    for (i, a) in lines.iter().enumerate() {
        for (j, b) in lines.iter().enumerate() {
            if i == j {
                continue;
            }
            let sum = &(a.clone() + b.clone()).get_magnitude();
            if *sum > max {
                max = *sum;
            }
        }
    }
    max
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn elements() {
        // Check reducing
        let list = [
            // Input and reduced version
            ("[[[[[9,8],1],2],3],4]", "[[[[0,9],2],3],4]"),
            ("[7,[6,[5,[4,[3,2]]]]]", "[7,[6,[5,[7,0]]]]"),
            ("[[6,[5,[4,[3,2]]]],1]", "[[6,[5,[7,0]]],3]"),
            (
                "[[3,[2,[1,[7,3]]]],[6,[5,[4,[3,2]]]]]",
                "[[3,[2,[8,0]]],[9,[5,[7,0]]]]",
            ),
            (
                "[[3,[2,[8,0]]],[9,[5,[4,[3,2]]]]]",
                "[[3,[2,[8,0]]],[9,[5,[7,0]]]]",
            ),
            (
                "[[[[0,7],4],[7,[[8,4],9]]],[1,1]]",
                "[[[[0,7],4],[[7,8],[6,0]]],[8,1]]",
            ),
        ];

        for pair in list {
            let list = SnailFishNumber::new(&pair.0);
            assert_eq!(list.to_string(), pair.0);
            let reduced = list.reduce();
            assert_eq!(reduced.to_string(), pair.1);
        }

        // Check single sum
        let a = SnailFishNumber::new("[[[[4,3],4],4],[7,[[8,4],9]]]");
        let b = SnailFishNumber::new("[1,1]");
        let sum = a + b;
        assert_eq!(sum.to_string(), "[[[[0,7],4],[[7,8],[6,0]]],[8,1]]");

        // Check summing a list
        let l = ["[1,1]", "[2,2]", "[3,3]", "[4,4]"]
            .iter()
            .map(|ln| SnailFishNumber::new(*ln))
            .collect::<Vec<_>>();
        let mut agg = l[0].clone();
        for ll in l.iter().skip(1) {
            agg = agg + ll.clone();
        }
        assert_eq!(agg.to_string(), "[[[[1,1],[2,2]],[3,3]],[4,4]]");

        let l = [
            "[[[0,[4,5]],[0,0]],[[[4,5],[2,6]],[9,5]]]",
            "[7,[[[3,7],[4,3]],[[6,3],[8,8]]]]",
            "[[2,[[0,8],[3,4]]],[[[6,7],1],[7,[1,6]]]]",
            "[[[[2,4],7],[6,[0,5]]],[[[6,8],[2,8]],[[2,1],[4,5]]]]",
            "[7,[5,[[3,8],[1,4]]]]",
            "[[2,[2,2]],[8,[8,1]]]",
            "[2,9]",
            "[1,[[[9,3],9],[[9,0],[0,7]]]]",
            "[[[5,[7,4]],7],1]",
            "[[[[4,2],2],6],[8,7]]",
        ]
        .iter()
        .map(|ln| SnailFishNumber::new(*ln))
        .collect::<Vec<_>>();

        let mut agg = l[0].clone();
        for ll in l.iter().skip(1) {
            agg = agg + ll.clone();
        }
        assert_eq!(
            agg.to_string(),
            "[[[[8,7],[7,7]],[[8,6],[7,7]]],[[[0,7],[6,6]],[8,7]]]"
        );

        // Check magnitudes
        let list = [
            ("[9,1]", 29),
            ("[1,9]", 21),
            ("[[9,1],[1,9]]", 129),
            ("[[1,2],[[3,4],5]]", 143),
            ("[[[[0,7],4],[[7,8],[6,0]]],[8,1]]", 1384),
            ("[[[[1,1],[2,2]],[3,3]],[4,4]]", 445),
            ("[[[[3,0],[5,3]],[4,4]],[5,5]]", 791),
            ("[[[[5,0],[7,4]],[5,5]],[6,6]]", 1137),
            (
                "[[[[8,7],[7,7]],[[8,6],[7,7]]],[[[0,7],[6,6]],[8,7]]]",
                3488,
            ),
        ];

        for (ln, res) in list {
            let e = SnailFishNumber::new(ln);
            assert_eq!(e.get_magnitude(), res);
        }
    }

    #[test]
    fn part1() {
        let a = "[[[0,[5,8]],[[1,7],[9,6]]],[[4,[1,2]],[[1,4],2]]]
[[[5,[2,8]],4],[5,[[9,9],0]]]
[6,[[[6,2],[5,6]],[[7,6],[4,7]]]]
[[[6,[0,7]],[0,9]],[4,[9,[9,0]]]]
[[[7,[6,4]],[3,[1,3]]],[[[5,5],1],9]]
[[6,[[7,3],[3,2]]],[[[3,8],[5,7]],4]]
[[[[5,4],[7,7]],8],[[8,3],8]]
[[9,3],[[9,9],[6,[4,9]]]]
[[2,[[7,7],7]],[[5,8],[[9,3],[0,2]]]]
[[[[5,2],5],[8,[3,7]]],[[5,[7,5]],[4,4]]]";
        let l = a.lines().map(SnailFishNumber::new).collect::<Vec<_>>();
        let mut agg = l[0].clone();
        for ll in l.iter().skip(1) {
            agg = agg + ll.clone();
        }
        assert_eq!(
            agg.to_string(),
            "[[[[6,6],[7,6]],[[7,7],[7,0]]],[[[7,7],[7,7]],[[7,8],[9,9]]]]"
        );

        assert_eq!(read_contents(&a).0, 4140);
    }

    #[test]
    fn part2() {
        let a = "[[[0,[5,8]],[[1,7],[9,6]]],[[4,[1,2]],[[1,4],2]]]
[[[5,[2,8]],4],[5,[[9,9],0]]]
[6,[[[6,2],[5,6]],[[7,6],[4,7]]]]
[[[6,[0,7]],[0,9]],[4,[9,[9,0]]]]
[[[7,[6,4]],[3,[1,3]]],[[[5,5],1],9]]
[[6,[[7,3],[3,2]]],[[[3,8],[5,7]],4]]
[[[[5,4],[7,7]],8],[[8,3],8]]
[[9,3],[[9,9],[6,[4,9]]]]
[[2,[[7,7],7]],[[5,8],[[9,3],[0,2]]]]
[[[[5,2],5],[8,[3,7]]],[[5,[7,5]],[4,4]]]";
        assert_eq!(read_contents(&a).1, 3993);
    }
}
