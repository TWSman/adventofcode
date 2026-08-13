use clap::Parser;
use colored::Colorize;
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

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
enum Pixel {
    Light,
    Dark,
}

impl Pixel {
    fn new(c: char) -> Self {
        match c {
            '#' => Pixel::Light,
            '.' => Pixel::Dark,
            _ => panic!(),
        }
    }
}

#[derive(Clone, Debug)]
struct Map {
    map: BTreeMap<Vec2D, Pixel>,
    algo: Vec<Pixel>,
    min_x: i64,
    max_x: i64,
    min_y: i64,
    max_y: i64,
    rounds: i64,
}

impl Map {
    fn new(points: BTreeMap<Vec2D, Pixel>, algo: Vec<Pixel>) -> Self {
        let max_x = points.keys().map(|v| v.x).max().unwrap();
        let max_y = points.keys().map(|v| v.y).max().unwrap();
        let min_x = points.keys().map(|v| v.x).min().unwrap();
        let min_y = points.keys().map(|v| v.y).min().unwrap();
        let width = max_x - min_x + 1;
        let height = max_y - min_y + 1;
        dbg!(&width);
        dbg!(&height);
        Self {
            map: points,
            algo,
            min_x,
            max_x,
            min_y,
            max_y,
            rounds: 0,
        }
    }

    fn print_grid(&self) {
        let min_x = self.min_x - self.rounds - 5;
        let min_y = self.min_y - self.rounds - 5;
        let max_x = self.max_x + self.rounds + 5;
        let max_y = self.max_y + self.rounds + 5;

        let default = if self.rounds % 2 == 0 {
            Pixel::Dark
        } else {
            self.algo[0]
        };
        for y in (min_y..=max_y).rev() {
            for x in min_x..=max_x {
                let l = Vec2D { x, y };
                match self.map.get(&l).unwrap_or(&default) {
                    Pixel::Light => {
                        print!("{}", "#".to_string().black().on_white());
                    }
                    Pixel::Dark => {
                        print!("{}", '.'.to_string().red().on_black());
                    }
                }
            }
            println!();
        }
        println!();
    }

    fn enhance(&mut self) {
        // Run a single step of the enhancement algorithm
        let min_x = self.min_x - self.rounds - 1;
        let min_y = self.min_y - self.rounds - 1;
        let max_x = self.max_x + self.rounds + 1;
        let max_y = self.max_y + self.rounds + 1;

        let mut new_map = BTreeMap::new();
        for y in min_y..=max_y {
            for x in min_x..=max_x {
                let l = Vec2D { x, y };
                let code = self.get_pixel_code(&l);
                new_map.insert(l, *self.algo.get(code).unwrap());
            }
        }
        self.rounds += 1;
        self.map = new_map
    }

    fn get_pixel_code(&self, v: &Vec2D) -> usize {
        let mut out: usize = 0;
        let shifts = [
            Vec2D { x: 1, y: -1 },
            Vec2D { x: 0, y: -1 },
            Vec2D { x: -1, y: -1 },
            Vec2D { x: 1, y: 0 },
            Vec2D { x: 0, y: 0 },
            Vec2D { x: -1, y: 0 },
            Vec2D { x: 1, y: 1 },
            Vec2D { x: 0, y: 1 },
            Vec2D { x: -1, y: 1 },
        ];
        let default = if self.rounds % 2 == 0 {
            Pixel::Dark
        } else {
            self.algo[0]
        };
        for (i, s) in shifts.iter().enumerate() {
            if self.map.get(&(*v + *s)).unwrap_or(&default) == &Pixel::Light {
                out += 2_usize.pow(i as u32);
            }
        }
        assert!(out <= 512);
        out
    }

    fn get_lighted(&self) -> i64 {
        assert!(self.rounds % 2 == 0);
        // These are the pixels that should have been affected
        // Assuming an even number of rounds, all other pixels should be back to Dark
        self.map.values().filter(|v| v == &&Pixel::Light).count() as i64
    }
}

fn read_map(cont: &str) -> Map {
    let algo = cont
        .lines()
        .next()
        .unwrap()
        .chars()
        .map(Pixel::new)
        .collect::<Vec<_>>();

    let points: BTreeMap<Vec2D, Pixel> = cont
        .lines()
        .skip(2)
        .enumerate()
        .flat_map(|(i, ln)| {
            let y = -i64::try_from(i).unwrap();
            ln.chars().enumerate().map(move |(j, c)| {
                let x = i64::try_from(j).unwrap();
                let h = Pixel::new(c);
                (Vec2D { x, y }, h)
            })
        })
        .collect::<BTreeMap<Vec2D, Pixel>>();
    assert_eq!(algo.len(), 512);
    Map::new(points, algo)
}

fn read_contents(cont: &str) -> (i64, i64) {
    let map = read_map(cont);
    map.print_grid();
    let part1 = get_answer(&map, 2);
    let part2 = get_answer(&map, 50);
    (part1, part2)
}

fn get_answer(map: &Map, steps: usize) -> i64 {
    let mut map = map.clone();
    for _ in 0..steps {
        map.enhance();
        if steps <= 2 {
            map.print_grid();
        }
    }
    map.get_lighted()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1() {
        let a = "..#.#..#####.#.#.#.###.##.....###.##.#..###.####..#####..#....#..#..##..###..######.###...####..#..#####..##..#.#####...##.#.#..#.##..#.#......#.###.######.###.####...#.##.##..#..#..#####.....#.#....###..#.##......#.....#..#..#..##..#...##.######.####.####.#.#...#.......#..#.#.#...####.##.#......#..#...##.#.##..#...##.#.##..###.#......#.#.......#.#.#.####.###.##...#.....####.#..#..#.##.#....##..#.####....##...##..#...#......#.#.......#.......##..####..#...#.#.#...##..#.#..###..#####........#..####......#..#

#..#.
#....
##..#
..#..
..###";
        assert_eq!(read_contents(&a).0, 35);
    }

    #[test]
    fn part2() {
        let a = "..#.#..#####.#.#.#.###.##.....###.##.#..###.####..#####..#....#..#..##..###..######.###...####..#..#####..##..#.#####...##.#.#..#.##..#.#......#.###.######.###.####...#.##.##..#..#..#####.....#.#....###..#.##......#.....#..#..#..##..#...##.######.####.####.#.#...#.......#..#.#.#...####.##.#......#..#...##.#.##..#...##.#.##..###.#......#.#.......#.#.#.####.###.##...#.....####.#..#..#.##.#....##..#.####....##...##..#...#......#.#.......#.......##..####..#...#.#.#...##..#.#..###..#####........#..####......#..#

#..#.
#....
##..#
..#..
..###";

        assert_eq!(read_contents(&a).0, 35);
    }
}
