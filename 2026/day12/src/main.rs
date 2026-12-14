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
    println!("Part 1 answer is {}", res);
    let elapsed = start.elapsed();
    println!("Execution lasted {elapsed:.2?}");
}

fn read_contents(cont: &str) -> i64 {
    let rooms = cont.split("\n\n\n").map(|ln| {
        let r = Room::new(ln); (r.name, r)}
    ).collect::<BTreeMap<_, _>>();
    for room in rooms.values() {
        room.print_grid(None);
    }
    let width = rooms.values().next().unwrap().width;
    let workshop = Workshop{rooms, room_width: width};
    workshop.print_room('T', 1);
    let part1 = 0;
    part1
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Ord, PartialOrd)]
enum Object {
    Empty,
    Wall,
}


impl Object {
    fn new(c: char) -> Self {
        match c {
            '#' => Self::Wall,
            '.' => Self::Empty,
            _ => panic!("Unknown character"),
        }
    }
}

#[derive(Debug, Clone)]
struct Workshop {
    rooms: BTreeMap<char, Room>,
    room_width: i64,
}

impl Workshop {
    fn print_room(&self, room: char, level: usize) {
        // 1 for non-recursive
        //let room = self.rooms.get(&room).unwrap();
        for row in 0..self.room_width.pow(level as u32) {
            for col in 0..self.room_width.pow(level as u32) {
                match self.get_coord_row(room, row as usize, col as usize, level)  {
                    Some(Object::Wall) => {
                        print!("{}", '#'.to_string().white().on_red());
                    }
                    Some(Object::Empty) => {
                        print!("{}", '.'.to_string().white().on_black());
                    }
                    None => {
                        print!("{}", ".".to_string().white().on_blue());
                    }
                }
            }
        }
    }

    fn get_coord(&self, room: char, row: usize, col: usize, level: usize) {
        let height = self.room_width.pow(level as u32);
        let width = self.room_width.pow(level as u32);
        let room = self.rooms.get(&room).unwrap();


    }
}

#[derive(Debug, Clone)]
struct Room {
    name: char,
    grid_rec: BTreeMap<Vec2D, char>,
    grid: BTreeMap<Vec2D, Object>,
    width: i64,
    distances: BTreeMap<(Dir, Dir), usize>,
}

impl Room {
    fn new(cont: &str) -> Self {
        let parts = cont.split("\n\n").collect::<Vec<_>>();
        dbg!(&parts);
        let name = parts[0].chars().skip(6).next().unwrap();
        dbg!(&name);

        let mut grid_rec = BTreeMap::new();
        for (i_ln, ln) in parts[1].lines().enumerate() {
            for (i_c, c) in ln.chars().enumerate() {
                grid_rec.insert(
                    Vec2D {
                        x: i_c as i64,
                        y: -(i_ln as i64),
                    },
                    c,
                );
            }
        }
        let mut grid = BTreeMap::new();

        for (i_ln, ln) in parts[2].lines().enumerate() {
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
        assert_eq!(max_y -min_y, max_x - min_x);
        let width = max_y - min_y + 1;
        let mut g = Self {
            name,
            grid_rec,
            grid,
            width,
            distances: BTreeMap::new(),
        };
        g.check_distances();
        g
    }

    fn get_coord_rec(&self, v: Vec2D) -> char {
        *self.grid_rec.get(&v).unwrap()
    }

    fn check_distances(&mut self) {
        for (i, dir1) in Dir::iter().enumerate() {
            for (j, dir2) in Dir::iter().enumerate() {
                if j >= i {
                    break;
                }
                let d = self.check_distance(dir1, dir2);
                self.distances.insert((dir1, dir2), d);
            }
        }
        

    }

    fn get_loc(&self, dir: Dir) -> Vec2D {
        match dir {
            Dir::N => {
                let x = (self.width -1) / 2;
                let y = 0;
                Vec2D {x,y}
            }
            Dir::E => {
                let x = self.width - 1;
                let y = -1 * (self.width - 1) / 2;
                Vec2D {x,y}
            }
            Dir::W => {
                let x = 0;
                let y = -1 * (self.width - 1) / 2;
                Vec2D {x,y}
            }
            Dir::S => {
                let x = (self.width -1) / 2;
                let y = -1 * (self.width - 1);
                Vec2D {x,y}
            }
        }
    }

    fn check_distance(&mut self, start: Dir, end: Dir) -> usize {
        // Returns 0 if no route can be found
        
        let start_point = self.get_loc(start);
        let end_point = self.get_loc(end);
        let mut queue = PriorityQueue::new();
        queue.push((start_point, 0), Reverse(0));
        let mut visited = BTreeSet::new();
        visited.insert(start_point);
        loop {
            if queue.is_empty() {
                return 0;
            }
            let ((loc, steps), prio) = queue.pop().unwrap();
            if loc == end_point {
                return steps;
            }
            for dir in Dir::iter() {
                let new_loc = loc + dir.get_dir_true_vec();
                if visited.contains(&new_loc) {
                    continue;
                }
                match self.grid.get(&new_loc) {
                    Some(Object::Wall) | None => continue,
                    Some(Object::Empty) => {},
                }
                visited.insert(new_loc);
                queue.push((new_loc, steps+1), Reverse(steps+1));
            }
        }
    }

    fn print_grid(&self, loc: Option<Vec2D>) {
        let min_x = 0;
        let max_x = self.width - 1;
        let min_y = -1 * self.width + 1;
        let max_y = 0;

        for y in (min_y..=max_y).rev() {
            for x in min_x..=max_x {
                let v = Vec2D { x, y };
                match self.grid.get(&v) {
                    Some(Object::Wall) => {
                        print!("{}", '#'.to_string().white().on_red());
                    }
                    Some(Object::Empty) if loc == Some(v) => {
                        print!("{}", '.'.to_string().white().on_red());
                    }
                    Some(Object::Empty) => {
                        print!("{}", '.'.to_string().white().on_black());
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
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1() {
        let big_t = "Room \"T\":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##";

        let mut room_big_t = Room::new(&big_t);
        room_big_t.print_grid(None);
        assert_eq!(room_big_t.check_distance(Dir::N, Dir::E), 4);
        assert_eq!(room_big_t.check_distance(Dir::N, Dir::S), 6);
        assert_eq!(room_big_t.check_distance(Dir::N, Dir::W), 8);

        let small_t = "Room \"t\":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##";

        let mut room_small_t = Room::new(&small_t);
        room_small_t.print_grid(None);

        assert_eq!(room_small_t.check_distance(Dir::N, Dir::E), 4);
        assert_eq!(room_small_t.check_distance(Dir::N, Dir::S), 0);
        assert_eq!(room_small_t.check_distance(Dir::N, Dir::W), 0);

        let a = "Room \"T\":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room \"t\":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room \"9\":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room \"2\":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##";
        assert_eq!(read_contents(&a), 19472200);
    }
}
