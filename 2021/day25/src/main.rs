use clap::Parser;
use colored::Colorize;
use shared::Dir;
use shared::Vec2D;
use std::collections::BTreeMap;
use std::collections::BTreeSet;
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
    println!("Part 1 answer is {}", res);
    let elapsed = start.elapsed();
    println!("Execution lasted {elapsed:.2?}");
}

#[derive(Debug, Clone)]
struct Grid {
    cucumbers: BTreeMap<Vec2D, Dir>,
    min_x: i64,
    max_x: i64,
    min_y: i64,
    max_y: i64,
}

impl Grid {
    fn new(cont: &str) -> Self {
        let min_x = 0;
        let max_x = cont.lines().next().unwrap().len() as i64 - 1;
        let max_y = 0;
        let min_y = -(cont.lines().count() as i64) + 1;
        let cucumbers: BTreeMap<Vec2D, Dir> = cont
            .lines()
            .enumerate()
            .flat_map(|(i, ln)| {
                let y = -i64::try_from(i).unwrap();
                ln.chars().enumerate().filter_map(move |(j, c)| {
                    let x = i64::try_from(j).unwrap();
                    if c == '.' {
                        None
                    } else {
                        let h = Dir::new(c);
                        Some((Vec2D { x, y }, h))
                    }
                })
            })
            .collect::<BTreeMap<Vec2D, Dir>>();
        Self {
            max_x,
            max_y,
            min_x,
            min_y,
            cucumbers,
        }
    }

    fn print_grid(&self) {
        let min_x = self.min_x;
        let min_y = self.min_y;
        let max_x = self.max_x;
        let max_y = self.max_y;

        for y in (min_y..=max_y).rev() {
            for x in min_x..=max_x {
                let l = Vec2D { x, y };
                match self.cucumbers.get(&l) {
                    Some(dir) => {
                        print!("{}", dir.get_char().to_string().red().on_black());
                    }
                    _ => {
                        print!("{}", '.'.to_string().white().on_black());
                    }
                }
            }
            println!();
        }
        println!();
    }

    fn all_moves(&mut self) -> usize {
        let n1 = self.move_dir(Dir::E);
        let n2 = self.move_dir(Dir::S);
        n1 + n2
    }

    fn move_dir(&mut self, dir: Dir) -> usize {
        let mut moves = BTreeSet::new();
        for (loc, _) in self.cucumbers.iter().filter(|(_, d)| **d == dir) {
            let mut check = *loc + dir.get_dir_true_vec();
            if dir == Dir::E {
                if check.x > self.max_x {
                    check.x = self.min_x;
                }
            } else if check.y < self.min_y {
                check.y = self.max_y;
            }
            if self.cucumbers.contains_key(&check) {
                continue;
            }
            moves.insert((*loc, check));
        }
        let n = moves.len();
        for (from, to) in moves.iter() {
            //println!("Move from {} to {}", from, to);
            self.cucumbers.remove(from);
            self.cucumbers.insert(*to, dir);
        }
        n
    }
}

fn read_contents(cont: &str) -> i64 {
    let grid = Grid::new(cont);
    grid.print_grid();
    get_part1(&grid)
}

fn get_part1(grid: &Grid) -> i64 {
    let mut grid = grid.clone();
    let mut n = 1;
    let mut i = 0;
    while n > 0 {
        i += 1;
        n = grid.all_moves();
        println!("i: {i}, moves: {}", n);
    }
    grid.print_grid();
    i
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1() {
        let a = "v...>>.vv>
.vv>>.vv..
>>.>v>...v
>>v>>.>.v.
v>v.vv.v..
>.>>..v...
.vv..>.>v.
v.v..>>v.v
....v..v.>";
        assert_eq!(read_contents(&a).0, 58);
    }

    #[test]
    fn grid() {
        let a = "..........
.>v....v..
.......>..
..........";
        let mut grid = Grid::new(&a);
        assert_eq!(grid.cucumbers.len(), 4);
        grid.print_grid();
        grid.move_dir(Dir::E);
        grid.move_dir(Dir::S);
        grid.print_grid();
        assert_eq!(grid.cucumbers.len(), 4);
    }
}
