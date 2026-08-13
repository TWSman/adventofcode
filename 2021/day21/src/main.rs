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
    println!("Part 2 answer is {} ({:.5e})", res.1, res.1 as f64);
    let elapsed = start.elapsed();
    println!("Execution lasted {:.2?}", elapsed);
}

fn read_contents(cont: &str) -> (i64, i128) {
    let players = cont.lines().map(Player::new).collect::<Vec<_>>();
    let part1 = get_part1(&players);
    let part2 = get_part2(&players);
    (part1, part2)
}

fn get_part1(players: &[Player]) -> i64 {
    let mut players = players.to_owned();
    let mut die = DeterministicDie::new(100);
    loop {
        let mut stop = false;
        for p in &mut players {
            p.take_turn(&mut die);
            if p.score >= 1000 {
                stop = true;
                break;
            }
        }
        if stop {
            break;
        }
    }
    players.iter().map(|p| p.score).min().unwrap() * (die.rolls as i64)
}

#[derive(Debug, Ord, PartialOrd, Hash, Eq, PartialEq, Clone)]
struct Universe {
    player1_loc: u8,
    player2_loc: u8,
    player1_score: u8,
    player2_score: u8,
    finished: bool,
}

impl Universe {
    fn update(&mut self, player: usize, roll: u8) {
        if player == 0 {
            self.player1_loc = (self.player1_loc + roll - 1) % 10 + 1;
            self.player1_score += self.player1_loc;
            if self.player1_score >= 21 {
                self.finished = true;
            }
        } else {
            self.player2_loc = (self.player2_loc + roll - 1) % 10 + 1;
            self.player2_score += self.player2_loc;
            if self.player2_score >= 21 {
                self.finished = true;
            }
        }
    }
}

fn get_part2(players: &[Player]) -> i128 {
    // Keep track of the different possible universes and their number
    let mut universes = BTreeMap::<Universe, i128>::new();
    let start_state = Universe {
        player1_loc: players[0].loc as u8,
        player2_loc: players[1].loc as u8,
        player1_score: 0,
        player2_score: 0,
        finished: false,
    };
    universes.insert(start_state, 1);
    let mut turn = 1;
    let mut player1_wins: i128 = 0;
    let mut player2_wins: i128 = 0;
    loop {
        println!("Turn: {turn}");
        turn += 1;
        let unique = universes.len();
        let total: i128 = universes.values().sum();
        println!(
            "{:.2e} Unique, {:.2e} ongoing, {:.2e} finished",
            unique as f64,
            total as f64,
            (player1_wins + player2_wins) as f64
        );

        let mut new_universes: BTreeMap<Universe, i128> = BTreeMap::new();
        for (universe, count) in universes.iter() {
            if universe.finished {
                if universe.player1_score >= 21 {
                    player1_wins += count;
                } else {
                    assert!(universe.player2_score >= 21);
                    player2_wins += count;
                }
                continue;
            }
            for roll in 3..=9 {
                let c = get_dirac_options(roll);
                let mut new_universe = universe.clone();
                new_universe.update(turn % 2, roll);
                if turn == 2 {
                    assert_eq!(new_universe.player2_score, 0);
                }
                *new_universes.entry(new_universe).or_default() += c * count;
            }
        }
        universes = new_universes;
        if universes.is_empty() {
            break;
        }
        if turn > 20 {
            // Game should be over by now
            panic!();
        }
    }
    player1_wins.max(player2_wins)
}

// Options for 3 rolls of 1-3:
//
// (1,1,1) = 3 // 1
//
// (1,1,2) = 4
// (1,2,1) = 4
// (2,1,1) = 4 // 3
//
// (1,2,2) = 5
// (2,1,2) = 5
// (2,2,1) = 5
// (1,1,3) = 5
// (1,3,1) = 5
// (3,1,1) = 5 // 6
//
// (2,2,2) = 6
// (2,1,3) = 6
// (1,2,3) = 6
// (2,3,1) = 6
// (1,3,2) = 6
// (3,2,1) = 6
// (3,1,2) = 6 // 7
//
// (2,2,3) = 7
// (2,3,2) = 7
// (3,2,2) = 7
// (1,3,3) = 7
// (3,1,3) = 7
// (3,3,1) = 7 // 6
//
// (3,3,2) = 8
// (3,2,3) = 8
// (2,3,3) = 8 // 3
//
// (3,3,3) = 9
//

fn get_dirac_options(roll: u8) -> i128 {
    match roll {
        3 => 1,
        4 => 3,
        5 => 6,
        6 => 7,
        7 => 6,
        8 => 3,
        9 => 1,
        _ => panic!(),
    }
}

#[derive(Debug, Clone, Copy)]
struct Player {
    loc: usize,
    score: i64,
}

#[derive(Debug)]
struct DeterministicDie {
    size: usize,
    rolls: usize,
}

impl DeterministicDie {
    fn new(size: usize) -> Self {
        Self {
            rolls: 0,
            size,
        }
    }

    fn roll(&mut self) -> usize {
        self.rolls += 1;
        (self.rolls - 1) % self.size + 1
    }
}

impl Player {
    fn new(ln: &str) -> Self {
        let splits = ln.split_whitespace().collect::<Vec<_>>();
        Self {
            loc: splits[4].parse::<usize>().unwrap(),
            score: 0,
        }
    }

    fn take_turn(&mut self, die: &mut DeterministicDie) {
        let moves: usize = (0..3).map(|_| die.roll()).sum();
        self.loc = (self.loc - 1 + moves) % 10 + 1;
        self.score += self.loc as i64;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1() {
        let a = "Player 1 starting position: 4
Player 2 starting position: 8";

        assert_eq!(read_contents(&a).0, 739785);
    }

    #[test]
    fn part2() {
        let a = "Player 1 starting position: 4
Player 2 starting position: 8";

        assert_eq!(read_contents(&a).1, 444356092776315);
    }
}
