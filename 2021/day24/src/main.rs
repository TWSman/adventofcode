use clap::Parser;
use std::collections::VecDeque;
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

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
enum Address {
    Number(i64),
    Register(char),
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
enum Operation {
    Add,
    Input,
    Multiply,
    Divide,
    Modulo,
    Equal,
}

#[derive(Debug, Clone, Copy)]
struct Instruction {
    target: char,
    operation: Operation,
    value: Address,
}

impl Address {
    fn new(ln: &str) -> Self {
        if let Ok(num) = ln.parse::<i64>() {
            Self::Number(num)
        } else {
            Self::Register(ln.chars().next().unwrap())
        }
    }
}

impl Instruction {
    fn new(ln: &str) -> Self {
        let words = ln.split_whitespace().collect::<Vec<_>>();
        let target = words[1].chars().next().unwrap();
        let value = if words.len() > 2 {
            Address::new(words[2])
        } else {
            Address::Number(0)
        };
        let operation = Operation::new(words[0]);
        Self {
            target,
            operation,
            value,
        }
    }
}

impl Operation {
    fn new(word: &str) -> Self {
        match word {
            "add" => Self::Add,
            "inp" => Self::Input,
            "mul" => Self::Multiply,
            "mod" => Self::Modulo,
            "div" => Self::Divide,
            "eql" => Self::Equal,
            _ => panic!("{} unknown command", word),
        }
    }
}

enum ProgramState {
    Running,
    Terminated,
}

#[derive(Clone, Debug)]
struct Program {
    instructions: Vec<Instruction>,
    blocks: Vec<ProgramBlock>,
    length: i64,
    x: i64,
    y: i64,
    z: i64,
    w: i64,
    ind: i64,
    input: VecDeque<i64>,
}

impl Program {
    fn new(instructions: Vec<Instruction>) -> Self {
        let mut blocks = Vec::new();
        if instructions.len() == 252 {
            let mut i = 0;
            while i < 252 {
                // Check that the program conforms to the assumed form
                // inp w
                assert_eq!(instructions[i].operation, Operation::Input);
                assert_eq!(instructions[i].target, 'w');
                // mul x 0
                assert_eq!(instructions[i + 1].operation, Operation::Multiply);
                assert_eq!(instructions[i + 1].target, 'x');
                assert_eq!(instructions[i + 1].value, Address::Number(0));
                // add x z
                assert_eq!(instructions[i + 2].operation, Operation::Add);
                assert_eq!(instructions[i + 2].target, 'x');
                assert_eq!(instructions[i + 2].value, Address::Register('z'));

                // mod x 26
                assert_eq!(instructions[i + 3].operation, Operation::Modulo);
                assert_eq!(instructions[i + 3].target, 'x');
                assert_eq!(instructions[i + 3].value, Address::Number(26));

                // div z *
                let var1 = match instructions[i + 4].value {
                    Address::Number(v) => v,
                    _ => panic!(),
                };
                // add x *
                let var2 = match instructions[i + 5].value {
                    Address::Number(v) => v,
                    _ => panic!(),
                };
                // eql x w
                assert_eq!(instructions[i + 6].operation, Operation::Equal);
                // eql x 0
                assert_eq!(instructions[i + 7].operation, Operation::Equal);
                // mul y 0
                assert_eq!(instructions[i + 8].operation, Operation::Multiply);
                // add y 25
                assert_eq!(instructions[i + 9].operation, Operation::Add);
                // mul y x
                assert_eq!(instructions[i + 10].operation, Operation::Multiply);
                // add y 1
                assert_eq!(instructions[i + 11].operation, Operation::Add);
                // mul z y
                assert_eq!(instructions[i + 12].operation, Operation::Multiply);
                // mul y 0
                assert_eq!(instructions[i + 13].operation, Operation::Multiply);
                // add y w
                assert_eq!(instructions[i + 14].operation, Operation::Add);
                // add y 6
                let var3 = match instructions[i + 15].value {
                    Address::Number(v) => v,
                    _ => panic!(),
                };
                // mul y x
                assert_eq!(instructions[i + 16].operation, Operation::Multiply);
                // add z y
                assert_eq!(instructions[i + 17].operation, Operation::Add);
                i += 18;
                if var2 > 0 {
                    // These are related
                    assert_eq!(var1, 1);
                } else  {
                    assert_eq!(var1, 26);
                }
                blocks.push(ProgramBlock { var1, var2, var3 });
            }
        }
        Self {
            instructions: instructions.clone(),
            ind: 0,
            x: 0,
            y: 0,
            z: 0,
            w: 0,
            blocks,
            input: VecDeque::new(),
            length: instructions.len().try_into().unwrap(),
        }
    }

    #[allow(dead_code)]
    fn reset(&mut self) {
        self.x = 0;
        self.y = 0;
        self.z = 0;
        self.w = 0;
        self.ind = 0;
    }

    #[allow(dead_code)]
    fn add_input(&mut self, val: i64) {
        self.input.push_back(val);
    }

    fn run_blocks(&self) -> i64 {
        let mut z = 0;
        for (block, input) in self.blocks.iter().zip(&self.input) {
            // if z == 0, z will stay 0 if input == z + var2;
            if z % 26 + block.var2 == *input {
                z /= block.var1;
            } else {
                z = (z / block.var1) * 26 + input + block.var3;
            }
        }
        z
    }

    // Return a set of rules i, j and diff
    // i.e. input[i] + diff == input[j]
    fn analyze_blocks(&self) -> Vec<(usize, usize, i64)> {
        // Analyze the blocks
        let mut out = Vec::new();
        for i in 0..14 {
            let mut accum = 0;
            if out.iter().filter(|(_, j, _)| i == *j).count() > 0 {
                // Skip indices that are already part of a pair
                continue;
            }
            let block_i = &self.blocks[i];
            for (j, block) in self.blocks.iter().enumerate().skip(i) {
                // Blocks with var1 == 1 push z to larger values
                // Blocks with var1 == 26 push z to smaller values
                // With a balanced number of both variants, we can create pairs
                if block.var1 == 1 {
                    accum += 1;
                } else {
                    accum -= 1;
                }
                if accum == 0 {
                    println!("{} and {} seem to be a pair", i, j);
                    // The results will balance each other
                    // out when variable 3 of first block
                    // and variable 2 of the later block are in balance
                    let diff = block_i.var3 + block.var2;
                    out.push((i, j, diff));
                    break;
                }
            }
        }
        assert_eq!(out.len() * 2, self.blocks.len());
        // There should be exactly half as many rules as there are blocks
        out
    }

    fn run(&mut self) -> ProgramState {
        if self.ind >= self.length || self.ind < 0 {
            return ProgramState::Terminated;
        }
        let inst = self.instructions.get(self.ind as usize).unwrap();
        let val = match inst.target {
            'z' => self.z,
            'x' => self.x,
            'y' => self.y,
            'w' => self.w,
            _ => panic!(),
        };
        let b = match inst.value {
            Address::Number(n) => n,
            Address::Register(cc) => match cc {
                'z' => self.z,
                'x' => self.x,
                'y' => self.y,
                'w' => self.w,
                _ => panic!(),
            },
        };
        let result = match inst.operation {
            Operation::Add => val + b,
            Operation::Multiply => val * b,
            Operation::Divide => {
                if b == 0 {
                    panic!("Dividing by zero");
                }
                val / b
            }
            Operation::Modulo => val % b,

            Operation::Equal => {
                if val == b {
                    1
                } else {
                    0
                }
            }
            Operation::Input => self.input.pop_front().unwrap(),
        };
        match inst.target {
            'z' => self.z = result,
            'x' => self.x = result,
            'y' => self.y = result,
            'w' => self.w = result,
            _ => panic!(),
        }
        self.ind += 1;
        ProgramState::Running
    }

    fn run_to_finish(&mut self) {
        //println!("Run to finish");
        loop {
            match self.run() {
                ProgramState::Terminated => break,
                _ => continue,
            }
        }
    }
}

fn number_to_vec(a: i64) -> VecDeque<i64> {
    let mut a = a;
    let mut rem;
    let mut out = VecDeque::new();
    while a > 0 {
        (a, rem) = (a / 10, a % 10);
        out.push_front(rem)
    }
    out
}

fn get_part2(rules: &Vec<(usize, usize, i64)>) -> i64 {
    let mut input = [9; 14];
    for (i, j, diff) in rules {
        if *diff < 0 {
            // With a negative difference index j needs to be the smaller one
            // To minimize the number, j should be 1
            input[*i] = 1 - diff;
            input[*j] = 1;
        } else {
            // With a positive difference index i needs to be the smaller one
            // To minimize the final number, i should be 1
            input[*i] = 1;
            input[*j] = 1 + diff;
        }
    }
    input
        .iter()
        .enumerate()
        .map(|(i, v)| v * 10_i64.pow(13 - i as u32))
        .sum()
}

fn get_part1(rules: &Vec<(usize, usize, i64)>) -> i64 {
    let mut input = [0; 14];
    for (i, j, diff) in rules {
        dbg!(&i);
        dbg!(&j);
        assert_eq!(input[*i], 0);
        assert_eq!(input[*j], 0);
        if *diff < 0 {
            // With a negative difference index i needs to be the larger one
            // To maximize the number i should be 9
            input[*i] = 9;
            input[*j] = 9 + diff;
        } else {
            // With a positive difference index j needs to be the larger one
            // To maximize the final numberj should be 9
            input[*i] = 9 - diff;
            input[*j] = 9;
        }
    }
    input
        .iter()
        .enumerate()
        .map(|(i, v)| v * 10_i64.pow(13 - i as u32))
        .sum()
}

#[derive(Debug, Copy, Clone)]
struct ProgramBlock {
    // Each block seems to have 3 variables
    var1: i64,
    var2: i64,
    var3: i64,
}

fn read_contents(cont: &str) -> (i64, i64) {
    let program: Vec<Instruction> = cont.lines().map(Instruction::new).collect();
    let program = Program::new(program);
    let rules = program.analyze_blocks();
    let part1 = get_part1(&rules);
    let part2 = get_part2(&rules);

    // Check that these are actually valid answers
    check_number(part1, &program);
    check_number(part2, &program);

    (part1, part2)
}

fn check_number(val: i64, program: &Program) {
    let mut program = program.clone();
    let input = number_to_vec(val);
    // Check that the number works with both methods
    program.input = input;
    assert_eq!(program.run_blocks(), 0);
    program.run_to_finish();
    assert_eq!(program.z, 0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn program() {
        let a = "inp x
mul x -1";
        let program: Vec<Instruction> = a.lines().map(Instruction::new).collect();
        let mut program = Program::new(program);
        program.add_input(2);
        program.run_to_finish();
        assert_eq!(program.x, -2);

        let b = "inp z
inp x
mul z 3
eql z x";

        let program: Vec<Instruction> = b.lines().map(Instruction::new).collect();
        let mut program = Program::new(program);
        program.add_input(2);
        program.add_input(6);
        program.run_to_finish();
        assert_eq!(program.z, 1);

        program.reset();
        program.add_input(2);
        program.add_input(7);
        program.run_to_finish();
        assert_eq!(program.z, 0);

        let c = "inp w
add z w
mod z 2
div w 2
add y w
mod y 2
div w 2
add x w
mod x 2
div w 2
mod w 2";
        let program: Vec<Instruction> = c.lines().map(Instruction::new).collect();
        let mut program = Program::new(program);
        program.add_input(31);
        program.run_to_finish();
        assert_eq!(program.w, 1);
        assert_eq!(program.x, 1);
        assert_eq!(program.y, 1);
        assert_eq!(program.z, 1);
    }

    #[test]
    fn test_number() {
        assert_eq!(number_to_vec(123), VecDeque::from(vec![1, 2, 3]));
        assert_eq!(number_to_vec(9128), VecDeque::from(vec![9, 1, 2, 8]));
    }

    #[test]
    fn blocks() {
        let c = fs::read_to_string("input.txt").expect("Should have been able to read the file");
        let program: Vec<Instruction> = c.lines().map(Instruction::new).collect();
        let mut program = Program::new(program);
        assert_eq!(program.blocks.len(), 14);
        let rules = program.analyze_blocks();
        dbg!(&rules);
        assert_eq!(rules.len(), 7);
        assert!(rules.contains(&(0, 13, 7)));
        assert!(rules.contains(&(1, 12, -6)));
        assert!(rules.contains(&(2, 3, 4)));
        assert!(rules.contains(&(4, 11, -2)));
        assert!(rules.contains(&(5, 8, 5)));
        assert!(rules.contains(&(6, 7, 3)));
        assert!(rules.contains(&(9, 10, -8)));
    }
}
