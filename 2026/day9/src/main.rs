use clap::Parser;
use colored::Colorize;
use shared::{Dir, Vec2D};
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
    let mut grid = Grid::new(cont);
    println!("Start from: ");
    grid.print_grid(None, 0);
    // First fill the grid based on local conditions
    // This is needed for part1
    grid.fill_forced();
    println!("After part1: ");
    grid.print_grid(None, 0);
    let part1 = grid.get_score();

    // For part2 the grid needs to be filled completely
    grid.fill_complete();
    println!("Finally: ");
    grid.print_grid(None, 0);
    let part2 = grid.get_score();
    (part1, part2)
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash)]
enum Object {
    Obstruction,
    Empty,
    Wire(Dir, Dir),
}

impl Object {
    fn new(c: char) -> Self {
        match c {
            '#' => Self::Obstruction,
            '.' => Self::Empty,
            '|' => Self::Wire(Dir::N, Dir::S),
            '-' => Self::Wire(Dir::E, Dir::W),
            'F' => Self::Wire(Dir::E, Dir::S),
            '7' => Self::Wire(Dir::S, Dir::W),
            'L' => Self::Wire(Dir::N, Dir::E),
            'J' => Self::Wire(Dir::N, Dir::W),
            _ => panic!("Unknown character"),
        }
    }

    fn to_char(self) -> char {
        match self {
            Self::Obstruction => '#',
            Self::Empty => '.',
            Self::Wire(Dir::N, Dir::S) => '|',
            Self::Wire(Dir::E, Dir::W) => '-',
            Self::Wire(Dir::E, Dir::S) => 'F',
            Self::Wire(Dir::S, Dir::W) => '7',
            Self::Wire(Dir::N, Dir::E) => 'L',
            Self::Wire(Dir::N, Dir::W) => 'J',
            _ => panic!("Are the directions in order?"),
        }
    }

    fn get_print_time(self) -> i64 {
        match self {
            Self::Obstruction => 0,
            Self::Empty => 0,
            Self::Wire(Dir::N, Dir::S) => 2,
            Self::Wire(Dir::E, Dir::W) => 3,
            Self::Wire(Dir::E, Dir::S) => 5, // F
            Self::Wire(Dir::S, Dir::W) => 7, // 7
            Self::Wire(Dir::N, Dir::E) => 11, // L
            Self::Wire(Dir::N, Dir::W) => 13, // J
            _ => panic!("Are the directions in order?"),
        }
    }

    fn from_directions(dir1: Dir, dir2: Dir) -> Self {
        assert!(dir1 != dir2);
        if dir1 < dir2 {
            Self::Wire(dir1, dir2)
        } else {
            Self::Wire(dir2, dir1)
        }
    }
}

#[derive(Debug, Clone)]
struct Grid {
    grid: BTreeMap<Vec2D, Object>,
    // Possible connections
    options: BTreeMap<Vec2D, BTreeSet<Dir>>,
    // Forced connections based on fixed neighbors
    forced: BTreeMap<Vec2D, BTreeSet<Dir>>,
    min_v: Vec2D, // Bottom left corner
    max_v: Vec2D, // Top right corner
}

#[derive(Debug, Copy, Clone, Eq, PartialEq)]
enum CircuitState {
    Complete,
    Incomplete,
    Wrong,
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
        Self {
            grid,
            options: BTreeMap::new(),
            forced: BTreeMap::new(),
            min_v: Vec2D { x: min_x, y: min_y },
            max_v: Vec2D { x: max_x, y: max_y },
        }
    }

    fn get_score(&self) -> i64 {
        self.grid
            .iter()
            .map(|(v, o)| o.get_print_time() * ((v.x) * 1000 + (-v.y) + 1))
            .sum()
    }

    fn print_grid(&self, hl: Option<Vec2D>, max_width: i64) {
        let min_x = self.min_v.x;
        let max_x = if max_width > 0 {
            self.max_v.x.min(min_x + max_width)
        } else {
            self.max_v.x
        };
        let min_y = self.min_v.y;
        let max_y = if max_width > 0 {
            self.max_v.y.min(min_y + max_width)
        } else {
            self.max_v.y
        };

        for y in (min_y..=max_y).rev() {
            print!("y: {y:04} ");
            for x in min_x..=max_x {
                let v = Vec2D { x, y };
                match self.grid.get(&v) {
                    Some(Object::Obstruction) => {
                        print!("{}", '#'.to_string().red().on_red());
                    }
                    Some(Object::Empty) if Some(v) == hl => {
                        print!("{}", '.'.to_string().red().on_green());
                    }
                    Some(Object::Empty) => {
                        if let Some(o) = self.options.get(&v) {
                            let count = o.len();
                            print!("{}", count.to_string().red().on_black());
                        } else {
                            print!("{}", '.'.to_string().red().on_black());
                        }
                    }
                    Some(c) if Some(v) == hl => {
                        print!("{}", c.to_char().to_string().black().on_green());
                    }
                    Some(c) => {
                        print!("{}", c.to_char().to_string().blue().on_black());
                    }
                    None => {
                        print!("{}", ".".white().on_black());
                    }
                }
            }
            println!();
        }
        println!();
    }

    fn fill_forced(&mut self) {
        // Fill the grid based on local conditions
        // Also update options
        let mut output = Vec::new();
        self.options = BTreeMap::new();
        loop {
            let mut changes = false;

            for x in self.min_v.x..=self.max_v.x {
                for y in self.min_v.y..=self.max_v.y {
                    let v = Vec2D { x, y };
                    if self.grid.get(&v) != Some(&Object::Empty) {
                        continue;
                    }
                    let mut open = Vec::new();
                    let mut forced = Vec::new();
                    for dir in Dir::iter() {
                        let v2 = v + dir.get_dir_true_vec();
                        match self.grid.get(&v2) {
                            None | Some(Object::Obstruction) => {}
                            Some(Object::Empty) => open.push(dir),
                            Some(Object::Wire(dir1, dir2)) => {
                                if *dir1 == dir.opposite() || *dir2 == dir.opposite() {
                                    open.push(dir);
                                    forced.push(dir);
                                }
                            }
                        }
                    }
                    if forced.len() == 2 {
                        let new_obj = Object::from_directions(forced[0], forced[1]);
                        self.grid.insert(v, new_obj);
                        output.push((v, new_obj));
                        changes = true;
                    } else if open.len() == 2 {
                        let new_obj = Object::from_directions(open[0], open[1]);
                        self.grid.insert(v, new_obj);
                        output.push((v, new_obj));
                        changes = true;
                    } else {
                        let opts = open.iter().copied().collect::<BTreeSet<_>>();
                        let opts_f = forced.iter().copied().collect::<BTreeSet<_>>();
                        self.options.insert(v, opts);
                        self.forced.insert(v, opts_f);
                    }
                }
            }
            if !changes {
                break;
            }
        }
    }

    fn insert(&mut self, v: Vec2D, obj: Object) {
        // Insert object to location v
        // Then update options for neighbors
        self.options.remove(&v);
        self.forced.remove(&v);
        if let Some(Object::Wire(_, _)) = self.grid.get(&v) {
            return;
        }
        self.grid.insert(v, obj);
        //let mut news = BTreeSet::new();
        if let Object::Wire(dir1, dir2) = obj {
            for dir in Dir::iter() {
                let v2 = v + dir.get_dir_true_vec();
                if let Some(opts) = self.options.get_mut(&v2) {
                    // Remove directions which do not match the opposites
                    if dir != dir1 && dir != dir2 {
                        opts.remove(&dir.opposite());
                        if opts.len() == 2 {
                            let dir1 = opts.iter().nth(0).unwrap();
                            let dir2 = opts.iter().nth(1).unwrap();
                            let obj = Object::from_directions(*dir1, *dir2);
                            self.insert(v2, obj);
                            //news.push(v2,
                        }
                    }
                }
                if let Some(opts_f) = self.forced.get_mut(&v2)
                    && (dir == dir1 || dir == dir2)
                {
                    opts_f.insert(dir.opposite());
                    if opts_f.len() == 2 {
                        let dir1 = opts_f.iter().nth(0).unwrap();
                        let dir2 = opts_f.iter().nth(1).unwrap();
                        let obj = Object::from_directions(*dir1, *dir2);
                        self.insert(v2, obj);
                    }
                }
            }
        }
    }

    fn fill_complete(&mut self) {
        // Look through options for each location.
        // Check for contradictions and either 
        loop {
            let mut changes = 0;
            let keys = self.options.keys().cloned().collect::<Vec<_>>();
            for v in keys {
                if let Some(Object::Wire(_, _)) = self.grid.get(&v) {
                    continue;
                }
                if let Some(Object::Obstruction) = self.grid.get(&v) {
                    continue;
                }
                let opts = self.options.get(&v).unwrap().clone();
                if opts.len() > 3 {
                    continue;
                }
                let mut forced = Vec::new();
                for dir in opts {
                    if self.forced.get(&v).unwrap().contains(&dir) {
                        forced.push(dir);
                        continue;
                    }
                    let mut test = self.clone();
                    let cands = test.options.get_mut(&v).unwrap();
                    cands.remove(&dir);
                    let dir1 = cands.iter().nth(0).unwrap();
                    let dir2 = cands.iter().nth(1).unwrap();
                    let obj = Object::from_directions(*dir1, *dir2);
                    test.insert(v, obj);
                    match test.check_circuit(Some(v)) {
                        CircuitState::Wrong => {
                            // Removing 'dir' leads to contradiction
                            // Thus this must be included
                            forced.push(dir);
                        }
                        CircuitState::Complete => {
                            println!("Found valid circuit");
                            self.grid = test.grid;
                            self.options = test.options;
                            self.forced = test.forced;
                            return;
                        }
                        _ => {}
                    }
                }
                if forced.len() == 2 {
                    changes += 1;
                    let dir1 = forced[0];
                    let dir2 = forced[1];
                    assert!(dir1 < dir2);
                    let obj = Object::from_directions(dir1, dir2);
                    self.insert(v, obj);
                }
            }
            if changes == 0 {
                break;
            }
        }
    }

    fn check_circuit(&self, start: Option<Vec2D>) -> CircuitState {
        // Check that the circuit is complete
        let c = self
            .grid
            .iter()
            .filter(|(_v, o)| **o != Object::Obstruction)
            .count();
        //println!("{c} circuit positions");
        let mut loc = State::new();
        if let Some(l) = start {
            loc.loc = l;
            let start_dir = match self.grid.get(&l) {
                None => panic!(),
                Some(Object::Wire(dir1, _dir2)) => *dir1,
                _ => panic!(),
            };
            loc.dir = start_dir;
        }

        let mut visited: BTreeSet<Vec2D> = BTreeSet::new();
        loop {
            if visited.contains(&loc.loc) {
                //println!("Found loop");
                break;
            }
            visited.insert(loc.loc);
            loc.loc = loc.loc + loc.dir.get_dir_true_vec();
            if let Some(Object::Wire(dir1, dir2)) = self.grid.get(&loc.loc) {
                if *dir1 == loc.dir.opposite() {
                    loc.dir = *dir2;
                } else if *dir2 == loc.dir.opposite() {
                    loc.dir = *dir1;
                }
            } else {
                return CircuitState::Incomplete;
            }
        }

        if visited.len() == c {
            CircuitState::Complete
        } else {
            CircuitState::Wrong
        }
    }
}

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
struct State {
    loc: Vec2D,
    dir: Dir,
}

impl State {
    fn new() -> Self {
        Self {
            loc: Vec2D { x: 0, y: 0 },
            dir: Dir::E,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1() {
        let b = "F-7
|#|
L-J";
        assert_eq!(read_contents(&b).0, 50104);
        let a = "...#..
......
F...F.
L..7..
......
...#..";
        assert_eq!(read_contents(&a).0, 290521);

        let c = "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";
        assert_eq!(read_contents(&c).0, 1853455);
    }

    #[test]
    fn part2() {
        let filled_a = "F-7#F7
L7|FJ|
FJLJFJ
L7F7L7
FJ|L7|
L-J#LJ";
        let grid = Grid::new(&filled_a);

        assert_eq!(grid.check_circuit(None), CircuitState::Complete);

        // This forms two loops
        let incomplete_a = "F-7#F7
L7|FJ|
FJLJFJ
L--7L7
F-7L7|
L-J#LJ";
        let grid = Grid::new(&incomplete_a);
        assert_eq!(grid.check_circuit(None), CircuitState::Wrong);

        assert_eq!(read_contents(&filled_a).1, 662985);

        let a = "...#..
......
F...F.
L..7..
......
...#..";
        let grid = Grid::new(&a);
        assert_eq!(grid.check_circuit(None), CircuitState::Incomplete);
        assert_eq!(read_contents(&a).1, 662985);

        let c = "..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";

        let c_filled = "F7F-7F7F-7
|||FJ||L7|
||||FJL-J|
|LJLJF---J
L--7#L---7
F--JF-7F7|
|F7#L7||||
|||F7|LJLJ
|||||L---7
LJLJL----J";
        assert_eq!(read_contents(&c_filled).1, 2663193);
        assert_eq!(read_contents(&c).1, 2663193);
    }
}
