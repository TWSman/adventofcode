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
    
    // 8478370876 is too low
    let elapsed = start.elapsed();
    println!("Execution lasted {elapsed:.2?}");
}

fn read_contents(cont: &str) -> (i64, i64) {
    let mut grid = Grid::new(cont);
    grid.print_grid(None, 0, None);
    grid.fill_forced();
    grid.print_grid(None, 40, None);
    let part1 = grid.get_score();
    let options = grid.fill_complete();
    grid.print_grid(None, 0, Some(&options));
    let part2 = grid.get_score();
    (part1, part2)
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd, Hash)]
enum Object {
    Obstruction,
    Empty,
    Vertical,
    Horizontal,
    CornerNe,
    CornerNw,
    CornerSe,
    CornerSw,
}

impl Object {
    fn new(c: char) -> Self {
        match c {
            '#' => Self::Obstruction,
            '.' => Self::Empty,
            '|' => Self::Vertical,
            '-' => Self::Horizontal,
            'F' => Self::CornerSe,
            '7' => Self::CornerSw,
            'L' => Self::CornerNe,
            'J' => Self::CornerNw,
            _ => panic!("Unknown character"),
        }
    }

    fn to_char(self) -> char {
        match self {
            Self::Obstruction => '#',
            Self::Empty => '.',
            Self::Vertical => '|',
            Self::Horizontal => '-',
            Self::CornerSe => 'F',
            Self::CornerSw => '7',
            Self::CornerNe => 'L',
            Self::CornerNw => 'J',
        }
    }

    fn get_print_time(self) -> i64 {
        match self {
            Self::Obstruction => 0,
            Self::Empty => 0,
            Self::Vertical => 2,
            Self::Horizontal => 3,
            Self::CornerSe => 5,  // F
            Self::CornerSw => 7,  // 7
            Self::CornerNe => 11, // L
            Self::CornerNw => 13, // J
        }
    }

    fn from_directions(dir1: Dir, dir2: Dir) -> Self {
        assert!(dir1 != dir2);
        match (dir1, dir2) {
            (Dir::N, Dir::S) | (Dir::S, Dir::N) => Self::Vertical,
            (Dir::E, Dir::W) | (Dir::W, Dir::E) => Self::Horizontal,

            (Dir::N, Dir::E) | (Dir::E, Dir::N) => Self::CornerNe,
            (Dir::N, Dir::W) | (Dir::W, Dir::N) => Self::CornerNw,
            (Dir::S, Dir::E) | (Dir::E, Dir::S) => Self::CornerSe,
            (Dir::S, Dir::W) | (Dir::W, Dir::S) => Self::CornerSw,
            _ => panic!(),
        }
    }

    fn valid_from(dir: Dir) -> BTreeSet<Self> {
        match dir {
            Dir::N => BTreeSet::from([Self::Vertical, Self::CornerSw, Self::CornerSe]),
            Dir::S => BTreeSet::from([Self::Vertical, Self::CornerNw, Self::CornerNe]),
            Dir::E => BTreeSet::from([Self::Horizontal, Self::CornerNw, Self::CornerSw]),
            Dir::W => BTreeSet::from([Self::Horizontal, Self::CornerNe, Self::CornerSe]),
        }
    }
}

#[derive(Debug, Clone)]
struct Grid {
    grid: BTreeMap<Vec2D, Object>,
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

    fn print_grid(&self, hl: Option<Vec2D>, max_width: i64, options: Option<&BTreeMap<Vec2D, BTreeSet<Object>>>) {
        let min_x = self.min_v.x;
        let max_x = if max_width > 0 {
            min_x + max_width
        } else {
            self.max_v.x
        };
        let min_y = self.min_v.y;
        let max_y = if max_width > 0 {
            min_y + max_width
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
                        if let  Some(o) = options {
                            let count = o.get(&v).unwrap().len();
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

    fn fill_forced(&mut self) -> Vec<(Vec2D, Object)> {
        let mut output = Vec::new();
        loop {
            let mut changes = false;

            for x in self.min_v.x..=self.max_v.x {
                for y in self.min_v.y..=self.max_v.y {
                    let v = Vec2D { x, y };
                    if self.grid.get(&v) != Some(&Object::Empty) {
                        continue;
                    }
                    let mut forced = Vec::new();
                    let mut open = Vec::new();
                    for dir in Dir::iter() {
                        // Order should be N, E, S, W
                        let v2 = v + dir.get_dir_true_vec();
                        match self.grid.get(&v2) {
                            None | Some(Object::Obstruction) => {}
                            Some(Object::Empty) => open.push(dir),
                            Some(Object::Vertical) => {
                                if dir == Dir::S || dir == Dir::N {
                                    open.push(dir);
                                    forced.push(dir);
                                }
                            }
                            Some(Object::Horizontal) => {
                                if dir == Dir::W || dir == Dir::E {
                                    open.push(dir);
                                    forced.push(dir);
                                }
                            }
                            Some(Object::CornerNe) => {
                                // If the corner is NE,
                                // we need to approach in a southward or westward direction
                                if dir == Dir::S || dir == Dir::W {
                                    open.push(dir);
                                    forced.push(dir);
                                }
                            }
                            Some(Object::CornerSe) => {
                                if dir == Dir::N || dir == Dir::W {
                                    open.push(dir);
                                    forced.push(dir);
                                }
                            }
                            Some(Object::CornerNw) => {
                                if dir == Dir::S || dir == Dir::E {
                                    open.push(dir);
                                    forced.push(dir);
                                }
                            }
                            Some(Object::CornerSw) => {
                                if dir == Dir::N || dir == Dir::E {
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
                    }
                    if open.len() == 2 {
                        let new_obj = Object::from_directions(open[0], open[1]);
                        self.grid.insert(v, new_obj);
                        output.push((v, new_obj));
                        changes = true;
                    }
                }
            }
            if !changes {
                break;
            }
        }
        output
        //self.print_grid(None);
    }


    fn fill_complete(&mut self) -> BTreeMap<Vec2D, BTreeSet<Object>> {
        // Look through options for each location. 
        //let mut options = self.find_options(None);
        let mut options = self.find_options(None);
        let mut solid;
        loop {
            let mut changes = 0;
            for (v,opts) in options.iter_mut() {
                let debug = false;
                let cands = opts.clone();
                for cand in cands {
                    let mut test = self.clone();
                    test.grid.insert(*v, cand);
                    test.fill_forced();
                    //test.print_grid(Some(*v));
                    match test.check_circuit(Some(*v), debug) {
                        CircuitState::Wrong => {
                            if debug {
                                println!("Wrong option");
                            }
                            opts.remove(&cand);
                        }
                        CircuitState::Complete => {
                            println!("Found valid circuit");
                            self.grid.insert(*v, *opts.first().unwrap());
                            self.fill_forced();
                            //self.print_grid(Some(*v), 0, None);
                            return BTreeMap::new();
                        }
                        _ if debug => {
                            println!("Incomplete circuit");
                        },
                        _ => {},
                    }
                }
                if debug {
                    dbg!(&v);
                    dbg!(&opts);
                }
                if opts.len() == 1 {
                    if debug {
                        println!("Only one option left for {v}: {:?}", opts.first().unwrap());
                    }
                    self.grid.insert(*v, *opts.first().unwrap());
                    self.fill_forced();
                    //let c = self.grid.iter().filter(|(_v, o)| **o == Object::Empty).count();
                    //println!("   {c} empty positions left");
                    changes += 1;
                }
            }
            if changes == 0 {
                println!("No changes made");
                break;
            }
            (options, solid) = self.update_options(&options);
            if options.is_empty() {
                panic!("Something went wrong");
            }
            while !solid.is_empty() {
                for (v, s) in &solid {
                    //println!("   Also found {s:?} for {v}");
                    let c = self.grid.iter().filter(|(_v, o)| **o == Object::Empty).count();
                    println!("   {c} empty positions left");
                    self.grid.insert(*v, *s);
                }
                self.fill_forced();
                // Update options will return an empty set if any location has no remaining options
                (options, solid) = self.update_options(&options);
                if options.is_empty() {
                    panic!("Something went wrong");
                }
            }
            let opt_count = options.values().map(|v| v.len()).sum::<usize>();
            println!("   with {opt_count} total options");
            //dbg!(&options);
        }
        options
    }


    fn check_circuit(&self, start: Option<Vec2D>, debug: bool) -> CircuitState {
        // Check that the circuit is complete
        let c = self
            .grid
            .iter()
            .filter(|(_v, o)| **o != Object::Obstruction)
            .count();
        //println!("{c} circuit positions");
        let mut loc = State::new();
        if let Some(l) = start {
            // By default start east, since that is an allowed direction from (0,0) which is
            // guaranteed to be a SE corner
            // For other locations east is not necessarily allowd
            loc.loc = l;
            let start_dir = match self.grid.get(&l) {
                None => panic!(),
                Some(Object::CornerSw) => Dir::W,
                Some(Object::CornerNw) => Dir::W,
                Some(Object::CornerSe) => Dir::E,
                Some(Object::CornerNe) => Dir::E,
                Some(Object::Horizontal) => Dir::E,
                Some(Object::Vertical) => Dir::N,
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
            match (loc.dir, self.grid.get(&loc.loc)) {
                (_, Some(Object::Vertical)) | (_, Some(Object::Horizontal)) => {}
                (Dir::N, Some(Object::CornerSw)) => {
                    loc.dir = Dir::W;
                }
                (Dir::N, Some(Object::CornerSe)) => {
                    loc.dir = Dir::E;
                }

                (Dir::S, Some(Object::CornerNw)) => {
                    loc.dir = Dir::W;
                }
                (Dir::S, Some(Object::CornerNe)) => {
                    loc.dir = Dir::E;
                }

                (Dir::W, Some(Object::CornerNe)) => {
                    loc.dir = Dir::N;
                }
                (Dir::W, Some(Object::CornerSe)) => {
                    loc.dir = Dir::S;
                }

                (Dir::E, Some(Object::CornerNw)) => {
                    loc.dir = Dir::N;
                }
                (Dir::E, Some(Object::CornerSw)) => {
                    loc.dir = Dir::S;
                }
                (d, o) => {
                    if debug {
                        println!("Reached {loc:?} from {d} but there is {o:?}");
                    }
                    return CircuitState::Incomplete;
                }
            }
        }

        if visited.len() == c {
            CircuitState::Complete
        } else {
            CircuitState::Wrong
        }
    }

    fn update_options(&self, options: &BTreeMap<Vec2D, BTreeSet<Object>>) -> (BTreeMap<Vec2D, BTreeSet<Object>>, Vec<(Vec2D, Object)>) {
        let mut output = BTreeMap::new();
        let mut solid = Vec::new();
        let valid_north = Object::valid_from(Dir::N);
        let valid_south = Object::valid_from(Dir::S);
        let valid_east = Object::valid_from(Dir::E);
        let valid_west = Object::valid_from(Dir::W);
        for (v, opts) in options.iter() {
            let mut opts_out = BTreeSet::new();
            if *self.grid.get(v).unwrap() != Object::Empty {
                continue;
            }

            let v_north = *v + Dir::N.get_dir_true_vec();
            let v_south = *v + Dir::S.get_dir_true_vec();
            let v_east = *v + Dir::E.get_dir_true_vec();
            let v_west = *v + Dir::W.get_dir_true_vec();

            let obj_north = self.grid.get(&v_north);
            let obj_south = self.grid.get(&v_south);
            let obj_east = self.grid.get(&v_east);
            let obj_west = self.grid.get(&v_west);

            for o in opts {
                match o {
                    Object::Vertical => {
                        if *obj_north.unwrap() != Object::Empty {
                            if !valid_north.contains(obj_north.unwrap()) {
                                continue;
                            }
                        } else if options.get(&v_north).unwrap().intersection(&valid_north).count() == 0 {
                            continue;
                        }
                        match obj_east {
                            Some(Object::Horizontal) | Some(Object::CornerSw) | Some(Object::CornerNw) => continue,
                            _ => {},
                        }
                        if *obj_south.unwrap() != Object::Empty {
                            if !valid_south.contains(obj_south.unwrap()) {
                                continue;
                            }
                        } else if options.get(&v_south).unwrap().intersection(&valid_south).count() == 0 {
                            continue;
                        }
                        match obj_west {
                            Some(Object::Horizontal) | Some(Object::CornerSe) | Some(Object::CornerNe) => continue,
                            _ => {},
                        }
                    }
                    Object::Horizontal => {
                        if *obj_west.unwrap() != Object::Empty {
                            if !valid_west.contains(obj_west.unwrap()) {
                                continue;
                            }
                        } else if options.get(&v_west).unwrap().intersection(&valid_west).count() == 0 {
                            continue;
                        }
                        match obj_north {
                            Some(Object::Vertical) | Some(Object::CornerSe) | Some(Object::CornerSw) => continue,
                            _ => {},
                        }
                        if *obj_east.unwrap() != Object::Empty {
                            if !valid_east.contains(obj_east.unwrap()) {
                                continue;
                            }
                        } else if options.get(&v_east).unwrap().intersection(&valid_east).count() == 0 {
                            continue;
                        }
                        match obj_south {
                            Some(Object::Vertical) | Some(Object::CornerNe) | Some(Object::CornerNw) => continue,
                            _ => {},
                        }
                    }

                    Object::CornerNe => {
                        if *obj_north.unwrap() != Object::Empty {
                            if !valid_north.contains(obj_north.unwrap()) {
                                continue;
                            }
                        } else if options.get(&v_north).unwrap().intersection(&valid_north).count() == 0 {
                            continue;
                        }
                        match obj_south {
                            Some(Object::Vertical) | Some(Object::CornerNe) | Some(Object::CornerNw) => continue,
                            _ => {},
                        }
                        if *obj_east.unwrap() != Object::Empty {
                            if !valid_east.contains(obj_east.unwrap()) {
                                continue;
                            }
                        } else if options.get(&v_east).unwrap().intersection(&valid_east).count() == 0 {
                            continue;
                        }
                        match obj_west {
                            Some(Object::Horizontal) | Some(Object::CornerSe) | Some(Object::CornerNe) => continue,
                            _ => {},
                        }
                    }
                    Object::CornerSe => {
                        if *obj_south.unwrap() != Object::Empty {
                            if !valid_south.contains(obj_south.unwrap()) {
                                continue;
                            }
                        } else if options.get(&v_south).unwrap().intersection(&valid_south).count() == 0 {
                            continue;
                        }
                        match obj_north {
                            Some(Object::Vertical) | Some(Object::CornerSe) | Some(Object::CornerSw) => continue,
                            _ => {},
                        }
                        if *obj_east.unwrap() != Object::Empty {
                            if !valid_east.contains(obj_east.unwrap()) {
                                continue;
                            }
                        } else if options.get(&v_east).unwrap().intersection(&valid_east).count() == 0 {
                            continue;
                        }
                        match obj_west {
                            Some(Object::Horizontal) | Some(Object::CornerSe) | Some(Object::CornerNe) => continue,
                            _ => {},
                        }
                    }
                    Object::CornerNw => {
                        if *obj_north.unwrap() != Object::Empty {
                            if !valid_north.contains(obj_north.unwrap()) {
                                continue;
                            }
                        } else if options.get(&v_north).unwrap().intersection(&valid_north).count() == 0 {
                            continue;
                        }
                        match obj_south {
                            Some(Object::Vertical) | Some(Object::CornerNe) | Some(Object::CornerNw) => continue,
                            _ => {},
                        }
                        if *obj_west.unwrap() != Object::Empty {
                            if !valid_west.contains(obj_west.unwrap()) {
                                continue;
                            }
                        } else if options.get(&v_west).unwrap().intersection(&valid_west).count() == 0 {
                            continue;
                        }
                        match obj_east {
                            Some(Object::Horizontal) | Some(Object::CornerNw) | Some(Object::CornerSw) => continue,
                            _ => {},
                        }
                    }
                    Object::CornerSw => {
                        if *obj_south.unwrap() != Object::Empty {
                            if !valid_south.contains(obj_south.unwrap()) {
                                continue;
                            }
                        } else if options.get(&v_south).unwrap().intersection(&valid_south).count() == 0 {
                            continue;
                        }
                        match obj_north {
                            Some(Object::Vertical) | Some(Object::CornerSe) | Some(Object::CornerSw) => continue,
                            _ => {},
                        }
                        if *obj_west.unwrap() != Object::Empty {
                            if !valid_west.contains(obj_west.unwrap()) {
                                continue;
                            }
                        } else if options.get(&v_west).unwrap().intersection(&valid_west).count() == 0 {
                            continue;
                        }
                        match obj_east {
                            Some(Object::Horizontal) | Some(Object::CornerNw) | Some(Object::CornerSw) => continue,
                            _ => {},
                        }
                    }
                    _ => {continue;}
                }
                opts_out.insert(*o);
            }
            if opts_out.is_empty() {
                //panic!("Options empty for {v}");
                return (BTreeMap::new(), Vec::new());
            }
            if opts_out.len() > 1 {
                output.insert(*v, opts_out);
            } else {
                solid.push((*v, *opts_out.first().unwrap()));
            }
        }
        (output, solid)
    }

    fn find_options(&self, options: Option<&BTreeMap<Vec2D, BTreeSet<Object>>>) -> BTreeMap<Vec2D, BTreeSet<Object>> {
        let mut output = BTreeMap::new();
        for x in self.min_v.x..=self.max_v.x {
            for y in self.min_v.y..=self.max_v.y {
                let v = Vec2D { x, y };
                if let Some(o) = options && !o.contains_key(&v) {
                    continue;
                }
                if self.grid.get(&v) != Some(&Object::Empty) {
                    continue;
                }
                //println!("Checking {v}");
                let mut open = Vec::new();
                let mut forced = Vec::new();
                for dir in Dir::iter() {
                    let v2 = v + dir.get_dir_true_vec();
                    match self.grid.get(&v2) {
                        None | Some(Object::Obstruction) => {}
                        Some(Object::Empty) => open.push(dir),
                        Some(Object::Vertical) => {
                            if dir == Dir::S || dir == Dir::N {
                                open.push(dir);
                                forced.push(dir);
                            }
                        }
                        Some(Object::Horizontal) => {
                            if dir == Dir::W || dir == Dir::E {
                                open.push(dir);
                                forced.push(dir);
                            }
                        }
                        Some(Object::CornerNe) => {
                            // If the corner is NE,
                            // we need to approach in a southward or westward direction
                            if dir == Dir::S || dir == Dir::W {
                                open.push(dir);
                                forced.push(dir);
                            }
                        }
                        Some(Object::CornerSe) => {
                            if dir == Dir::N || dir == Dir::W {
                                open.push(dir);
                                forced.push(dir);
                            }
                        }
                        Some(Object::CornerNw) => {
                            if dir == Dir::S || dir == Dir::E {
                                open.push(dir);
                                forced.push(dir);
                            }
                        }
                        Some(Object::CornerSw) => {
                            if dir == Dir::N || dir == Dir::E {
                                open.push(dir);
                                forced.push(dir);
                            }
                        }
                    }
                }
                let mut opts = BTreeSet::new();
                if open.contains(&Dir::N)
                    && open.contains(&Dir::S)
                    && !forced.contains(&Dir::W)
                    && !forced.contains(&Dir::E)
                {
                    opts.insert(Object::Vertical);
                }
                if open.contains(&Dir::E)
                    && open.contains(&Dir::W)
                    && !forced.contains(&Dir::S)
                    && !forced.contains(&Dir::N)
                {
                    opts.insert(Object::Horizontal);
                }
                if open.contains(&Dir::N)
                    && open.contains(&Dir::E)
                    && !forced.contains(&Dir::S)
                    && !forced.contains(&Dir::W)
                {
                    opts.insert(Object::CornerNe);
                }
                if open.contains(&Dir::N)
                    && open.contains(&Dir::W)
                    && !forced.contains(&Dir::S)
                    && !forced.contains(&Dir::E)
                {
                    opts.insert(Object::CornerNw);
                }
                if open.contains(&Dir::S)
                    && open.contains(&Dir::E)
                    && !forced.contains(&Dir::N)
                    && !forced.contains(&Dir::W)
                {
                    opts.insert(Object::CornerSe);
                }
                if open.contains(&Dir::S)
                    && open.contains(&Dir::W)
                    && !forced.contains(&Dir::N)
                    && !forced.contains(&Dir::E)
                {
                    opts.insert(Object::CornerSw);
                }
                if opts.len() <= 1 {
                    panic!("There should be more options");
                }
                if let Some(o) = options {
                    opts.retain(|oo| o.get(&v).unwrap().contains(oo))
                }
                output.insert(v, opts);
            }
        }
        output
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

        assert_eq!(grid.check_circuit(None, false), CircuitState::Complete);

        // This forms two loops
        let incomplete_a = "F-7#F7
L7|FJ|
FJLJFJ
L--7L7
F-7L7|
L-J#LJ";
        let grid = Grid::new(&incomplete_a);
        assert_eq!(grid.check_circuit(None), false, CircuitState::Wrong);

        assert_eq!(read_contents(&filled_a).1, 662985);

        let a = "...#..
......
F...F.
L..7..
......
...#..";
        let grid = Grid::new(&a);
        assert_eq!(grid.check_circuit(None, false), CircuitState::Incomplete);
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
