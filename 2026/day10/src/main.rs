use clap::Parser;
use colored::Colorize;
use priority_queue::PriorityQueue;
use shared::{Dir, Vec2D};
use std::cmp::Reverse;
use std::collections::BTreeMap;
use std::collections::BTreeSet;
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
    let mut grids = cont.split("\n\n").map(Grid::new).collect::<Vec<_>>();
    let part1 = grids.iter_mut().map(|g| g.get_part1()).product();
    let part2 = grids.iter_mut().map(|g| g.get_part2()).product();
    (part1, part2)
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
enum Object {
    Robot,
    Empty(Flags),
    Wall,
    Shelter,
}

impl Object {
    fn new(c: char) -> Self {
        match c {
            '#' => Self::Wall,
            '.' => Self::Empty(Flags(0)),
            '@' => Self::Robot,
            'S' => Self::Shelter,
            _ => panic!("Unknown character"),
        }
    }
}

#[derive(Debug, Clone, Copy, Ord, PartialOrd, Eq, PartialEq)]
struct Flags(u8);

impl Flags {
    const FLAG_N: u8 = 1 << 0;
    const FLAG_E: u8 = 1 << 1;
    const FLAG_S: u8 = 1 << 2;
    const FLAG_W: u8 = 1 << 3;

    fn contains(&self, dir: Dir) -> bool {
        match dir {
            Dir::N => self.0 & Self::FLAG_N != 0,
            Dir::E => self.0 & Self::FLAG_E != 0,
            Dir::S => self.0 & Self::FLAG_S != 0,
            Dir::W => self.0 & Self::FLAG_W != 0,
        }
    }

    fn union(&mut self, rhs: &Flags) {
        self.0 |= rhs.0
    }

    fn set(&mut self, dir: Dir) {
        match dir {
            Dir::N => {
                self.0 |= Self::FLAG_N;
            }
            Dir::E => {
                self.0 |= Self::FLAG_E;
            }
            Dir::S => {
                self.0 |= Self::FLAG_S;
            }
            Dir::W => {
                self.0 |= Self::FLAG_W;
            }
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
    dead_ends: BTreeSet<Vec2D>,
    distances: BTreeMap<Vec2D, i64>,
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

        for robot in &robots {
            grid.insert(*robot, Object::Empty(Flags(0)));
        }
        for shelter in &shelters {
            grid.insert(*shelter, Object::Empty(Flags(0)));
        }
        // These should already be in order since Every robot starts on row 1 and every shelter is
        // on the lowermost row
        let mut s = Self {
            grid,
            robots,
            shelters,
            distances: BTreeMap::new(),
            dead_ends: BTreeSet::new(),
            min_v: Vec2D { x: min_x, y: min_y },
            max_v: Vec2D { x: max_x, y: max_y },
        };
        s.analyze();
        s
    }

    fn analyze(&mut self) {
        let min_x = self.min_v.x;
        let max_x = self.max_v.x;
        let min_y = self.min_v.y;
        let max_y = self.max_v.y;

        let mut paths = Vec::new();
        for y in min_y..=max_y {
            for x in min_x..=max_x {
                let v = Vec2D { x, y };
                if let Some(Object::Empty(_)) = self.grid.get(&v) {
                    let mut flags = Flags(0);
                    for dir in Dir::iter() {
                        let v2 = v + dir.get_dir_true_vec();
                        if let Some(Object::Empty(_)) = self.grid.get(&v2) {
                            flags.set(dir);
                        }
                    }
                    if flags == Flags(0) {
                        panic!();
                    }
                    if flags.0.count_ones() == 1
                        && !self.shelters.contains(&v)
                        && !self.robots.contains(&v)
                    {
                        paths.push(v);
                    }
                    self.grid.insert(v, Object::Empty(flags));
                }
            }
        }
        //let mut paths = self.dead_ends.iter().cloned().collect::<Vec<_>>();
        loop {
            let mut changes = false;
            if paths.is_empty() {
                break;
            }
            let mut new_paths = Vec::new();
            for loc in &paths {
                let mut open = 0;
                if let Some(Object::Empty(flags)) = self.grid.get(loc) {
                    for dir in Dir::iter() {
                        if !flags.contains(dir) {
                            continue;
                        }
                        let v2 = *loc + dir.get_dir_true_vec();
                        if self.dead_ends.contains(&v2) {
                            continue;
                        }
                        open += 1;
                        if self.robots.contains(&v2) {
                            continue;
                        }
                        if self.shelters.contains(&v2) {
                            continue;
                        }
                        if new_paths.contains(&v2) {
                            continue;
                        }
                        new_paths.push(v2);
                    }
                }
                if open <= 1 {
                    self.dead_ends.insert(*loc);
                    changes = true;
                }
            }
            paths = new_paths;
            if !changes {
                break;
            }
        }
    }

    fn update_distances(&mut self) {
        loop {
            let mut changes = false;
            for v in &self.dead_ends {
                if self.distances.contains_key(v) {
                    continue;
                }
                if let Some(Object::Empty(flags)) = self.grid.get(v) {
                    for dir in Dir::iter() {
                        if !flags.contains(dir) {
                            continue;
                        }
                        let v2 = *v + dir.get_dir_true_vec();
                        if let Some(steps) = self.distances.get(&v2) {
                            self.distances.insert(*v, steps + 1);
                            changes = true;
                        }
                    }
                }
            }
            if !changes {
                break;
            }
        }
    }

    fn print_grid(&self, locs: &[Vec2D]) {
        let max_steps = self.distances.values().max().unwrap_or(&0);
        let min_x = self.min_v.x;
        let max_x = self.max_v.x;
        let min_y = self.min_v.y;
        let max_y = self.max_v.y;
        println!();

        for y in (min_y..=max_y).rev() {
            for x in min_x..=max_x {
                let v = Vec2D { x, y };
                match self.grid.get(&v) {
                    Some(Object::Wall) => {
                        print!("{}", '#'.to_string().white().on_white());
                    }
                    Some(Object::Empty(_)) if self.shelters.contains(&v) => {
                        print!("{}", 'S'.to_string().red().on_black());
                    }
                    Some(Object::Empty(_)) if self.robots.contains(&v) => {
                        print!("{}", '@'.to_string().red().on_black());
                    }
                    Some(Object::Empty(_)) => {
                        let c = if *max_steps > 0 {
                            self.distances
                                .get(&v)
                                .unwrap_or(&0)
                                .to_string()
                                .chars()
                                .next()
                                .unwrap()
                        } else {
                            '.'
                        };
                        if locs.contains(&v) {
                            print!("{}", c.to_string().white().on_red());
                        } else if self.dead_ends.contains(&v) {
                            print!("{}", c.to_string().red().on_blue());
                        } else {
                            print!("{}", c.to_string().white().on_black());
                        }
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

    fn get_part1(&mut self) -> i64 {
        let n = self.robots.len();
        let mut s = 0;

        for i in 0..n {
            s += self.solve_robot(i);
        }
        self.update_distances();
        self.print_grid(&[]);
        s
    }

    fn solve_robot(&mut self, index: usize) -> i64 {
        let robot = self.robots[index];
        let target = self.shelters[index];
        //println!("Search path for robot {robot}");
        let mut queue = PriorityQueue::new();
        let prio = Reverse(target.manhattan(&robot));
        queue.push((robot, 0), prio);
        let mut loops = 0;
        let mut visited = BTreeMap::new();

        loop {
            if queue.is_empty() {
                println!("Empty queue");
                break;
            }
            loops += 1;
            let ((loc, steps), _prio) = queue.pop().unwrap();
            visited.insert(loc, steps);
            let flags = match self.grid.get(&loc) {
                Some(Object::Empty(f)) => f,
                _ => panic!(),
            };
            for dir1 in Dir::iter() {
                if !flags.contains(dir1) {
                    continue;
                }
                let new_loc = loc + dir1.get_dir_true_vec();
                if self.dead_ends.contains(&new_loc) {
                    continue;
                }
                if visited.contains_key(&new_loc) {
                    continue;
                }
                if new_loc == target {
                    println!("Reached end in {} steps and {} loops", steps + 1, loops);
                    for (k, v) in visited.iter() {
                        self.distances.insert(*k, steps + 1 - *v);
                    }
                    self.distances.insert(new_loc, 0);
                    return steps + 1;
                }
                let prio = target.manhattan(&new_loc) + steps + 1;
                queue.push((new_loc, steps + 1), Reverse(prio));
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
        queue.push((state, 0), prio);
        println!("Getting part2");
        let mut j = 0;

        let mut visited: BTreeSet<i64> = BTreeSet::new();

        loop {
            j += 1;
            if queue.is_empty() {
                println!("Empty queue");
                break;
            }
            let ((state, steps), _prio) = queue.pop().unwrap();
            let steps = steps + 1;
            let flags = state
                .locs
                .iter()
                .map(|v| match self.grid.get(v) {
                    Some(Object::Empty(f)) => f,
                    _ => panic!(),
                })
                .collect::<Vec<_>>();
            let mut flags_c = Flags(0);
            for f in &flags {
                flags_c.union(f);
            }
            let hash = state.locs.iter().map(|v| v.x).sum::<i64>()
                + state.locs.iter().map(|v| v.y).sum::<i64>();
            visited.insert(hash);

            for dir in Dir::iter() {
                if !flags_c.contains(dir) {
                    continue;
                }
                let mut finished = 0;
                let mut new_state = state.clone();
                let mut moved = 0;
                for (i, (v, t)) in state.locs.iter().zip(&self.shelters).enumerate() {
                    let f = &flags[i];
                    let loc_cand = if f.contains(dir) {
                        *v + dir.get_dir_true_vec()
                    } else {
                        *v
                    };
                    moved += 1;
                    if loc_cand == *t {
                        finished += 1;
                    }
                    new_state.locs[i] = loc_cand;
                }
                if moved == 0 {
                    // At least one of the robots must end in a space that is not a dead end
                    continue;
                }
                let hash = new_state.locs.iter().map(|v| v.x).sum::<i64>()
                    * new_state.locs.iter().map(|v| v.y).sum::<i64>();
                if visited.contains(&hash) {
                    println!("Already visited");
                    continue;
                }
                if finished == self.robots.len() {
                    println!("Reached end in {} steps and {j} loops", steps);
                    return steps;
                }
                let prio = Reverse(
                    new_state
                        .locs
                        .iter()
                        .map(|v| self.distances.get(v).unwrap_or(&999))
                        .max()
                        .unwrap()
                        + steps,
                );
                queue.push((new_state, steps), prio);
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

        let d = "
#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";

        let mut grid0 = Grid::new(b);
        let mut grid1 = Grid::new(c);
        let mut grid2 = Grid::new(d);
        assert_eq!(grid0.get_part1(), 28);
        assert_eq!(grid1.get_part1(), 36);
        assert_eq!(grid2.get_part1(), 48);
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
        assert_eq!(read_contents(&a).1, 16 * 21 * 34);
    }

    #[test]
    fn flags() {
        let mut f = Flags(0);
        assert!(!f.contains(Dir::N));
        f.set(Dir::N);
        assert!(f.contains(Dir::N));
        assert!(!f.contains(Dir::S));
        assert!(!f.contains(Dir::W));
        f.set(Dir::W);
        assert!(f.contains(Dir::N));
        assert!(!f.contains(Dir::S));
        assert!(f.contains(Dir::W));
    }
}
