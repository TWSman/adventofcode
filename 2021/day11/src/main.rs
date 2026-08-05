use clap::Parser;
use colored::Colorize;
use shared::AllDir;
use shared::Vec2D;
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
    println!("Execution lasted {elapsed:.2?}");
}

#[derive(Debug, Clone)]
struct Octopus {
    energy: u32,
    has_flashed: bool,
}

impl Octopus {
    fn evolve(&mut self) {
        self.has_flashed = false;
        self.energy += 1;
    }

    fn flash(&mut self) {
        assert!(self.energy > 9);
        if self.has_flashed {
            panic!("One octopus can only flash once per step"); // Should not happen
        }
        self.has_flashed = true;
        self.energy = 0;
    }
}

#[derive(Debug, Clone)]
struct Grid {
    map: BTreeMap<Vec2D, Octopus>,
}

impl Grid {
    fn print_grid(&self) {
        let min_x = self.map.keys().map(|v| v.x).min().unwrap() - 1;
        let max_x = self.map.keys().map(|v| v.x).max().unwrap() + 1;
        let min_y = self.map.keys().map(|v| v.y).min().unwrap() - 1;
        let max_y = self.map.keys().map(|v| v.y).max().unwrap() + 1;

        for y in (min_y..=max_y).rev() {
            for x in min_x..=max_x {
                let l = Vec2D { x, y };
                match self.map.get(&l) {
                    Some(octopus) if octopus.energy > 9 => {
                        print!("{}", (octopus.energy % 10).to_string().blue().on_black());
                    }
                    Some(octopus) if octopus.has_flashed => {
                        print!("{}", octopus.energy.to_string().white().on_black());
                    }
                    Some(octopus) => {
                        print!("{}", octopus.energy.to_string().red().on_black());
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
    fn new(cont: &str) -> Self {
        let map = cont
            .lines()
            .enumerate()
            .flat_map(|(i, ln)| {
                let y = -i64::try_from(i).unwrap();
                ln.chars().enumerate().map(move |(j, c)| {
                    let x = i64::try_from(j).unwrap();
                    let energy = c.to_digit(10).unwrap();

                    (
                        Vec2D { x, y },
                        Octopus {
                            energy,
                            has_flashed: false,
                        },
                    )
                })
            })
            .collect::<BTreeMap<Vec2D, Octopus>>();
        Self { map }
    }

    fn evolve(&mut self) -> usize {
        let mut flash_count = 0;
        let mut flashes = Vec::new();
        for (_, octopus) in self.map.iter_mut() {
            octopus.evolve();
        }

        for (l, octopus) in self.map.iter_mut() {
            if octopus.energy > 9 {
                octopus.flash();
                flashes.push(*l);
                flash_count += 1;
            }
        }

        loop {
            if flashes.is_empty() {
                break;
            }
            let flash = flashes.pop().unwrap();
            for dir in AllDir::iterator() {
                let loc = flash + dir.get_dir_true_vec();
                if let Some(octopus) = self.map.get_mut(&loc) {
                    octopus.energy += 1;
                    if octopus.energy > 9 {
                        octopus.flash();
                        flashes.push(loc);
                        flash_count += 1;
                    }
                }
            }
        }

        for (_, octopus) in self.map.iter_mut() {
            if octopus.has_flashed {
                octopus.energy = 0;
            }
        }
        flash_count
    }
}

fn read_contents(cont: &str) -> (i64, i64) {
    let grid = Grid::new(cont);
    let part1 = get_part1(&grid);
    let part2 = get_part2(&grid);
    (part1, part2)
}

fn get_part1(grid: &Grid) -> i64 {
    let mut grid = grid.clone();
    let mut total_flashes = 0;
    grid.print_grid();
    for _ in 0..100 {
        total_flashes += grid.evolve();
    }
    grid.print_grid();
    total_flashes as i64
}

fn get_part2(grid: &Grid) -> i64 {
    let mut grid = grid.clone();
    let n = grid.map.len();
    for i in 0..999 {
        if grid.evolve() == n {
            grid.print_grid();
            return i + 1;
        }
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1() {
        let a = "11111
19991
19191
19991
11111";
        assert_eq!(read_contents(&a).0, 259);

        let a = "5483143223
2745854711
5264556173
6141336146
6357385478
4167524645
2176841721
6882881134
4846848554
5283751526";
        assert_eq!(read_contents(&a).0, 1656);
    }

    #[test]
    fn part2() {
        let a = "5483143223
2745854711
5264556173
6141336146
6357385478
4167524645
2176841721
6882881134
4846848554
5283751526";
        assert_eq!(read_contents(&a).1, 195);
    }
}
