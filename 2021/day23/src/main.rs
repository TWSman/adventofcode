use clap::Parser;
use colored::Colorize;
use priority_queue::PriorityQueue;
use std::cmp::Reverse;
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
    let state = State::new(cont);
    state.print_grid();
    let part1 = find_cost(&state, false);
    let part2 = find_cost(&state, true);
    (part1, part2)
}

fn to_state_string(cont: &str) -> String {
    cont.lines()
        .flat_map(|ln| ln.chars().filter(|c| c != &' ' && c != &'#'))
        .collect::<String>()
}

fn get_cost(c: char) -> i64 {
    match c {
        'A' => 1,
        'B' => 10,
        'C' => 100,
        'D' => 1000,
        '.' => 0,
        _ => panic!(),
    }
}

fn get_entry(room: usize) -> usize {
    // Returns the entry point for the given room position
    match room % 4 {
        3 => 2,
        0 => 4,
        1 => 6,
        2 => 8,
        _ => panic!(),
    }
}

#[derive(Debug, Eq, PartialEq, Hash, Ord, PartialOrd, Clone)]
struct State {
    state: Vec<char>,
    cost: i64,
}

impl State {
    fn new(ln: &str) -> Self {
        Self {
            state: to_state_string(ln).chars().collect::<Vec<_>>(),
            cost: 0,
        }
    }

    fn get_locations(&self) -> Vec<(usize, char)> {
        self.state
            .iter()
            .enumerate()
            .filter_map(|(i, c)| if c != &'.' { Some((i, *c)) } else { None })
            .collect::<Vec<_>>()
    }

    fn get_locations_filtered(&self) -> Vec<(usize, char)> {
        // Return only locations that are free to move
        let mut out = Vec::new();
        for (loc, c) in self.get_locations() {
            if self.in_place(loc) {
                continue;
            }
            if loc <= 14 {
                // Hallway and top row of rooms are free to move
                out.push((loc, c));
            } else if self.state.get(loc - 4) == Some(&'.') {
                // Otherwise check that the space above
                // is free
                out.push((loc, c));
            }
        }
        out
    }

    fn get_index(&self, ind: usize) -> char {
        *self.state.get(ind).unwrap()
    }

    fn in_place(&self, loc: usize) -> bool {
        if loc < 11 {
            return false; // In hall
        }
        // Check this index should move
        let c = self.state.get(loc).unwrap();

        // A, B, C, D to 11,12,13,14
        let s = *c as usize - 'A' as usize + 11;

        if !(4 + loc - s).is_multiple_of(4) {
            false // Wrong column
        } else {
            // Correct column
            let mut i = loc + 4;
            while i < self.state.len() {
                // Check next row
                if self.state[i] != *c {
                    // Need to move to make room for others
                    return false;
                }
                i += 4;
            }
            // Nothing was found
            true
        }
    }

    fn find_all_moves(&self) -> Vec<(usize, char, usize, usize)> {
        // Returns (start, char, target, steps)
        let mut out = Vec::new();
        for (loc, c) in self.get_locations_filtered() {
            for (target, steps) in self.find_moves(c, loc) {
                out.push((loc, c, target, steps))
            }
        }
        out
    }

    fn check_room(&self, c: char, t: usize) -> usize {
        // Check if we can move to room
        let mut t_act = t;
        let mut valid_t = 0;
        let mut room_ind = 0;
        while t_act < self.state.len() {
            if let Some(c2) = self.state.get(t_act) {
                // Not empty and not correct
                if *c2 != '.' && *c2 != c {
                    // This room contains extra amphipods
                    valid_t = 0;
                    break;
                }
                if *c2 == '.' {
                    // Empty
                    valid_t = t_act;
                    room_ind += 1;
                }
                t_act += 4;
            } else {
                break;
            }
        }
        if valid_t == 0 {
            // Should not move to this room
            0
        } else {
            room_ind
        }
    }

    // Returns (target, steps)
    fn find_moves(&self, c: char, start: usize) -> Vec<(usize, usize)> {
        // part2 not needed?
        if self.in_place(start) {
            // Already in place no need to move
            return vec![];
        }
        let mut moves = Vec::new();

        // A, B, C, D to 11,12,13,14
        let target_room = c as usize - 'A' as usize + 11;

        if start > 10 {
            let target_ind = self.check_room(c, target_room);
            let start_ind = (start - 7) / 4;
            let crossing_start = get_entry(start);
            if target_ind > 0 {
                let valid_t = target_room + 4 * (target_ind - 1);
                let crossing_end = get_entry(valid_t);

                let i_start = crossing_end.min(crossing_start) + 1;
                let i_end = crossing_end.max(crossing_start) - 1;
                let mut blocked = false;
                for i in i_start..=i_end {
                    if self.get_index(i) != '.' {
                        blocked = true;
                    }
                }
                if !blocked {
                    let steps = i_end - i_start + 2 + target_ind + start_ind;
                    moves.push((valid_t, steps));
                    return moves;
                }
            }
            // Can't move directly to target
            // Scan to right
            let mut steps = 0;
            for target in (crossing_start + 1)..=10 {
                steps += 1;
                if target != 10 && target % 2 == 0 {
                    continue;
                }
                if self.state.get(target) != Some(&'.') {
                    break;
                }
                moves.push((target, start_ind + steps))
            }
            // Scan to left
            let mut steps = 0;
            for target in (0..=(crossing_start - 1)).rev() {
                steps += 1;
                if target != 0 && target % 2 == 0 {
                    continue;
                }
                if self.state.get(target) != Some(&'.') {
                    break;
                }
                moves.push((target, start_ind + steps))
            }
            return moves;
        }

        if start <= 10 {
            let target_ind = self.check_room(c, target_room);
            if target_ind == 0 {
                return vec![];
            }
            let valid_t = target_room + 4 * (target_ind - 1);
            // Found target room
            // Next check if we can move there
            let crossing = get_entry(valid_t);
            let i_start = crossing.min(start) + 1;
            let i_end = crossing.max(start) - 1;
            for i in i_start..=i_end {
                if self.get_index(i) != '.' {
                    return vec![];
                }
            }
            let steps = (start as isize - crossing as isize).unsigned_abs();
            moves.push((valid_t, steps + target_ind));
            // If a valid move is found return that move
            return moves;
        }
        panic!();
    }

    fn get_hash(&self) -> String {
        self.state.iter().collect::<String>()
    }

    fn coord_to_ind(&self, x: usize, y: usize) -> Option<usize> {
        // x goes from 0 to 12
        if y == 1 && x > 0 && x < 12 {
            return Some(x - 1);
        }
        if y <= 1 {
            // 0 and the rest of 1
            return None;
        }
        if (y > 3 && self.state.len() == 19) || y > 5 {
            return None;
        }

        let row = y - 2;
        let room = match x {
            3 => 11,
            5 => 12,
            7 => 13,
            9 => 14,
            _ => return None,
        };

        Some(room + row * 4)
    }

    fn print_grid(&self) {
        let max_y = if self.state.len() == 19 { 4 } else { 6 };
        for y in 0..=max_y {
            for x in 0..=12 {
                if let Some(ind) = self.coord_to_ind(x, y) {
                    match *self.state.get(ind).unwrap() {
                        '.' => {
                            print!("{}", ".".black().on_black());
                        }
                        c => {
                            if (c == 'A' && x == 3)
                                || (c == 'B' && x == 5)
                                || (c == 'C' && x == 7)
                                || (c == 'D' && x == 9)
                            {
                                print!("{}", c.to_string().red().on_black());
                            } else {
                                print!("{}", c.to_string().yellow().on_black());
                            }
                        }
                    }
                } else if y == 0 && x > 0 && x < 11 {
                    print!("{}", format!("{}", x - 1).red().on_blue());
                } else {
                    print!("{}", "#".blue().on_blue());
                }
            }
            println!();
        }
        println!("Cost {}", self.cost);
    }
}

fn find_cost(state: &State, part2: bool) -> i64 {
    let mut state = state.clone();
    let target_state = if part2 {
        "...........ABCDABCDABCDABCD".chars().collect::<Vec<_>>()
    } else {
        "...........ABCDABCD".chars().collect::<Vec<_>>()
    };

    if part2 {
        for c in ['D', 'C', 'B', 'A', 'D', 'B', 'A', 'C'].iter().rev() {
            state.state.insert(15, *c);
        }
        state.print_grid();
    }
    let mut queue = PriorityQueue::new();
    let mut seen = BTreeMap::new();
    let prio = 0;
    seen.insert(state.get_hash(), state.cost);
    queue.push(state.clone(), Reverse(prio));
    let mut loops = 0;

    loop {
        if queue.is_empty() {
            break;
        }
        let (state, _prio) = queue.pop().unwrap();
        if state.state == target_state {
            println!(
                "Found target with cost {} after {} loops",
                state.cost, loops
            );
            return state.cost;
        }

        if let Some(old_cost) = seen.get(&state.get_hash())
            && *old_cost < state.cost
        {
            continue;
        }

        assert_eq!(state.state.len(), target_state.len());
        loops += 1;
        if loops % 100_000 == 0 {
            println!("loops: {}, queue size: {}", loops, queue.len());
        }
        if loops > 5_000_000 {
            break;
        }

        for (start, c, end, steps) in state.find_all_moves() {
            let mut new_state = state.clone();
            let cost = (steps as i64) * get_cost(c);
            new_state.cost += cost;
            new_state.state[end] = c;
            new_state.state[start] = '.';

            let hash = new_state.get_hash();
            if let Some(old_cost) = seen.get(&hash)
                && *old_cost < new_state.cost
            {
                continue;
            }
            let prio = new_state.cost;
            seen.insert(hash, new_state.cost);
            queue.push(new_state, Reverse(prio));
        }
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1() {
        let a = "#############
#...........#
###B#C#B#D###
  #A#D#C#A#
  #########";
        let state = State::new(a);
        assert_eq!(
            state.state,
            "...........BCBDADCA".chars().collect::<Vec<char>>()
        );
        let locs = state.get_locations();
        assert!(locs.contains(&(11, 'B')));
        assert!(locs.contains(&(12, 'C')));
        assert!(locs.contains(&(13, 'B')));
        assert!(locs.contains(&(14, 'D')));
        assert!(locs.contains(&(15, 'A')));
        assert!(locs.contains(&(16, 'D')));
        assert!(locs.contains(&(17, 'C')));
        assert!(locs.contains(&(18, 'A')));

        assert_eq!(state.find_moves('B', 13).len(), 7);
        let move_b = state.find_moves('B', 13);
        assert!(move_b.contains(&(3, 4)));

        // Returns (start, char, target, steps)
        assert!(state.find_all_moves().contains(&(13, 'B', 3, 4)));

        state.print_grid();
        assert_eq!(find_cost(&state, false), 12521);
    }

    #[test]
    fn part2() {
        let a = "#############
#...........#
###B#C#B#D###
  #A#D#C#A#
  #########";
        let state = State::new(a);
        assert_eq!(find_cost(&state, true), 44169);
    }

    #[test]
    fn state_test() {
        let a = "#############
#AA.........#
###.#B#C#D###
  #.#B#C#D#
  #########";
        let state = State::new(a);

        // 'A' should move 2 steps from 1 to 11
        assert_eq!(state.find_moves('A', 1), vec![(15, 3)]);

        let b = "#############
#AA...A.C.B.#
###.#.#.#D###
  #.#.#C#D#
  #B#B#C#D#
  #A#B#C#D#
  #########";
        let state = State::new(b);
        assert_eq!(state.find_moves('A', 1), vec![]);
        assert_eq!(state.find_moves('B', 9), vec![]);
        assert_eq!(state.find_moves('B', 9), vec![]);
        assert_eq!(state.find_moves('C', 7), vec![(13, 2)]);

        let potential_moves = state.get_locations_filtered();

        assert_eq!(potential_moves.len(), 6);
        assert!(potential_moves.contains(&(0, 'A')));
        assert!(potential_moves.contains(&(1, 'A')));
        assert!(potential_moves.contains(&(5, 'A')));
        assert!(potential_moves.contains(&(7, 'C')));
        assert!(potential_moves.contains(&(9, 'B')));
        assert!(potential_moves.contains(&(19, 'B')));

        assert_eq!(state.find_moves('B', 19), vec![(16, 7)]);

        let c = "#############
#...........#
###B#C#B#D###
  #A#D#C#A#
  #########";
        let state = State::new(c);

        let potential_moves = state.get_locations_filtered();
        assert_eq!(potential_moves.len(), 4);
        assert!(potential_moves.contains(&(11, 'B')));
        assert!(potential_moves.contains(&(12, 'C')));
        assert!(potential_moves.contains(&(13, 'B')));
        assert!(potential_moves.contains(&(14, 'D')));

        assert_eq!(state.find_moves('B', 11).len(), 7);
        assert_eq!(state.find_moves('C', 12).len(), 7);
        assert_eq!(state.find_moves('B', 13).len(), 7);
        assert_eq!(state.find_moves('D', 14).len(), 7);

        assert_eq!(state.find_all_moves().len(), 28);
    }
}
