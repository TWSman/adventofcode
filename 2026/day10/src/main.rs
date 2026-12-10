use clap::Parser;
use colored::Colorize;
use priority_queue::PriorityQueue;
use shared::{Dir, Vec2D};
use std::cmp::Reverse;
use std::collections::BTreeMap;
use std::fs;
use std::time::Instant;
use strum::IntoEnumIterator;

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
    println!("Part 2 answer is {:?}", res.1);
    let elapsed = start.elapsed();
    println!("Execution lasted {elapsed:.2?}");
}

fn read_contents(cont: &str) -> (i64, i64) {
    let grids = cont.split("\n\n").map(Grid::new).collect::<Vec<_>>();
    let part1 = grids.iter().map(|g| g.get_part1()).product();
    let part2 = grids.iter().map(|g| g.get_part2()).product();
    (part1, part2)
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
enum Object {
    Robot,
    Empty,
    Wall,
    Shelter,
}

impl Object {
    fn new(c: char) -> Self {
        match c {
            '#' => Self::Wall,
            '.' => Self::Empty,
            '@' => Self::Robot,
            'S' => Self::Shelter,
            _ => panic!("Unknown character"),
        }
    }
}

#[derive(Debug, Clone)]
struct Grid {
    grid: BTreeMap<Vec2D, Object>,
    robots: Vec<Vec2D>,
    shelters: Vec<Vec2D>,
    min_v: Vec2D, // Bottom left corner
    max_v: Vec2D, // Top right corner
}

impl Grid {
    fn new(cont: &str) -> Self {
        let mut grid = BTreeMap::new();
        for (i_ln, ln) in cont.lines().enumerate() {
            for (i_c, c) in ln.chars().enumerate() {
                grid.insert(
                    Vec2D {
                        x: i_c as i64,
                        y: -(i_ln as i64),
                    },
                    Object::new(c),
                );
            }
        }
        let min_x = grid.keys().map(|v| v.x).min().unwrap();
        let max_x = grid.keys().map(|v| v.x).max().unwrap();
        let min_y = grid.keys().map(|v| v.y).min().unwrap();
        let max_y = grid.keys().map(|v| v.y).max().unwrap();
        let robots = grid
            .iter()
            .filter_map(|(v, o)| if *o == Object::Robot { Some(v) } else { None })
            .cloned()
            .collect::<Vec<Vec2D>>();
        let shelters = grid
            .iter()
            .filter_map(|(v, o)| if *o == Object::Shelter { Some(v) } else { None })
            .cloned()
            .collect::<Vec<Vec2D>>();
        // These should already be in order since Every robot starts on row 1 and every shelter is
        // on the lowermost row
        Self {
            grid,
            robots,
            shelters,
            min_v: Vec2D { x: min_x, y: min_y },
            max_v: Vec2D { x: max_x, y: max_y },
        }
    }

    fn print_grid(&self, locs: &[Vec2D]) {
        let min_x = self.min_v.x;
        let max_x = self.max_v.x;
        let min_y = self.min_v.y;
        let max_y = self.max_v.y;

        for y in (min_y..=max_y).rev() {
            for x in min_x..=max_x {
                let v = Vec2D { x, y };
                match self.grid.get(&v) {
                    Some(Object::Wall) => {
                        print!("{}", '#'.to_string().white().on_white());
                    }
                    Some(Object::Empty) if locs.contains(&v) => {
                        print!("{}", '.'.to_string().white().on_red());
                    }
                    Some(Object::Empty) => {
                        print!("{}", '.'.to_string().white().on_black());
                    }
                    Some(Object::Robot) if locs.contains(&v) => {
                        print!("{}", '@'.to_string().red().on_red());
                    }
                    Some(Object::Robot) => {
                        print!("{}", '@'.to_string().red().on_black());
                    }
                    Some(Object::Shelter) if locs.contains(&v) => {
                        print!("{}", 'S'.to_string().black().on_red());
                    }
                    Some(Object::Shelter) => {
                        print!("{}", 'S'.to_string().red().on_black());
                    }
                    None => {
                        print!("{}", ".".to_string().white().on_blue());
                    }
                }
            }
            println!();
        }
        println!();
    }

    fn get_part1(&self) -> i64 {
        self.robots
            .iter()
            .zip(self.shelters.clone())
            .map(|(v, t)| self.solve_robot(v, &t))
            .sum()
    }

    fn solve_robot(&self, robot: &Vec2D, target: &Vec2D) -> i64 {
        //println!("Search path for robot {robot}");
        let mut queue = PriorityQueue::new();
        let prio = Reverse(target.manhattan(robot));
        queue.push((*robot, 0), prio);

        loop {
            if queue.is_empty() {
                println!("Empty queue");
                break;
            }
            let ((loc, steps), _prio) = queue.pop().unwrap();
            for dir in Dir::iter() {
                let new_loc = loc + dir.get_dir_true_vec();
                match self.grid.get(&new_loc) {
                    Some(Object::Robot) | Some(Object::Wall) => {} // No point in going back to start, and
                    // can't go through walls
                    Some(Object::Shelter) => {
                        // Reached shelter
                        return steps + 1;
                    }
                    Some(Object::Empty) => {
                        queue.push(
                            (new_loc, steps + 1),
                            Reverse(target.manhattan(robot) + steps + 1),
                        );
                    }
                    None => {
                        panic!()
                    }
                }
            }
        }
        0
    }

    fn get_part2(&self) -> i64 {
        let mut queue = PriorityQueue::new();
        let state = State {
            locs: self.robots.clone(),
        };
        let prio = Reverse(
            self.robots
                .iter()
                .zip(&self.shelters)
                .map(|(v1, v2)| v1.manhattan(v2))
                .max()
                .unwrap(),
        );
        queue.push((state, Dir::S, 0), prio);
        // Setting prev_dir to S prevents from trying N on the next loop
        println!("Getting part2");
        self.print_grid(&[]);
        let mut j = 0;

        loop {
            j += 1;
            if queue.is_empty() {
                println!("Empty queue");
                break;
            }
            let ((state, prev_dir, steps), _prio) = queue.pop().unwrap();
            let steps = steps + 1;
            for dir in Dir::iter() {
                if dir == prev_dir.opposite() {
                    // No point in going back in the previous direction
                    continue;
                }
                let mut finished = 0;
                let mut moved = 0;
                let mut new_state = state.clone();
                for (i, v) in state.locs.iter().enumerate() {
                    let loc_cand = *v + dir.get_dir_true_vec();
                    let mut new_loc = *v;
                    match self.grid.get(&loc_cand) {
                        Some(Object::Wall) => {
                            if self.grid.get(v) == Some(&Object::Shelter) {
                                finished += 1;
                            }
                        }
                        Some(Object::Shelter) => {
                            // Reached shelter
                            finished += 1;
                            moved += 1;
                            new_loc = loc_cand;
                        }
                        Some(Object::Empty) | Some(Object::Robot) => {
                            moved += 1;
                            new_loc = loc_cand;
                        }
                        None => {
                            panic!()
                        }
                    }
                    new_state.locs[i] = new_loc;
                }
                if finished == self.robots.len() {
                    println!("Reached end in {} steps and {j} loops", steps);
                    return steps;
                }
                if moved > 0 {
                    let prio = Reverse(
                        new_state
                            .locs
                            .iter()
                            .zip(&self.shelters)
                            .map(|(v1, v2)| v1.manhattan(v2))
                            .max()
                            .unwrap()
                            + steps,
                    );
                    queue.push((new_state, dir, steps), prio);
                }
            }
        }
        0
    }
}

#[derive(Debug, Clone, Eq, Hash, PartialEq)]
struct State {
    locs: Vec<Vec2D>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1() {
        let a = "
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";
        assert_eq!(read_contents(&a).0, 48384);
    }

    #[test]
    fn part2() {
        let a = "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";

        let b = "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################";

        let c = "#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################";

        let d = "#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";

        let grid0 = Grid::new(b);
        let grid1 = Grid::new(c);
        let grid2 = Grid::new(d);
        assert_eq!(grid2.get_part2(), 34);
        assert_eq!(grid1.get_part2(), 16);
        assert_eq!(grid0.get_part2(), 21);
        //assert_eq!(read_contents(&a).1, 16 * 21 * 34);
    }
}
