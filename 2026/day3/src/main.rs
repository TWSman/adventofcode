use clap::Parser;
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
    println!("Part 1 answer is {}", res.0);
    println!("Part 2 answer is {}", res.1);
    let elapsed = start.elapsed();
    println!("Execution lasted {elapsed:.2?}");
}

fn read_contents(cont: &str) -> (i64, i64) {
    let trees = read_grid(cont);

    let part1 = get_part1(&trees);
    let part2 = get_part2(&trees);
    (part1, part2)
}

fn read_grid(cont: &str) -> BTreeSet<(i64, i64)> {
    let mut trees: BTreeSet<(i64, i64)> = BTreeSet::new();
    for (i_ln, ln) in cont.lines().enumerate() {
        for (i_c, c) in ln.chars().enumerate() {
            match c {
                '.' => {
                    continue;
                }
                '#' => {
                    trees.insert((i_c as i64, i_ln as i64));
                }
                _ => {
                    panic!("Unknown character");
                }
            }
        }
    }
    println!("Found {} trees", trees.len());
    trees
}

fn get_part1(trees: &BTreeSet<(i64, i64)>) -> i64 {
    let width = trees.iter().map(|(x, _y)| x).max().unwrap();
    let height = trees.iter().map(|(_x, y)| y).max().unwrap();
    let width = width.min(height);
    let mut count = 0;
    // Loop over all trees and check if each tree is the top left corner of a square
    for (x, y) in trees.iter() {
        for square_size in 1..=*width {
            if !trees.contains(&(*x + square_size, *y)) {
                continue;
            }
            if !trees.contains(&(*x, y + square_size)) {
                continue;
            }
            if !trees.contains(&(*x + square_size, y + square_size)) {
                continue;
            }
            count += 1;
        }
    }
    count
}

fn get_part2(trees: &BTreeSet<(i64, i64)>) -> i64 {
    let width = trees.iter().map(|(x, _y)| x).max().unwrap();
    let height = trees.iter().map(|(_x, y)| y).max().unwrap();
    let width = width.min(height);
    let mut count = 0;
    // Loop over all trees and check if each tree is the top left corner of a square
    // Or the left corner
    for (x, y) in trees.iter() {
        for dx in 1..=*width {
            for dy in 0..=*width {
                let (x2, y2) = (x + dx, y + dy);
                if !trees.contains(&(x2, y2)) {
                    continue;
                }
                let (x3, y3) = (x2 + dy, y2 - dx);
                if !trees.contains(&(x3, y3)) {
                    continue;
                }
                let (x4, y4) = (x3 - dx, y3 - dy);
                if !trees.contains(&(x4, y4)) {
                    continue;
                }
                /*
                println!(
                    "Found square with x= {}, y = {}, dx = {}, dy = {}",
                    x, y, dx, dy
                );*/
                count += 1;
            }
        }
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1() {
        let a = "#...#
.....
.....
.....
#...#";
        assert_eq!(read_contents(&a).0, 1);
        let b = ".#..#
.....
.....
.#..#
.....";
        assert_eq!(read_contents(&b).0, 1);

        let c = "#.###
.##.#
##.##
.#.#.
.##.#";
        assert_eq!(read_contents(&c).0, 1);

        let d = ".##..
.##.#
.....
#.##.
..##.";
        assert_eq!(read_contents(&d).0, 2);

        let e = "#.#.#
.....
#.#.#
.....
#.#.#";
        assert_eq!(read_contents(&e).0, 5);

        let f = "#####
#####
#####
#####
#####";
        assert_eq!(read_contents(&f).0, 30);
    }

    #[test]
    fn part2() {
        let a = "#...#
.....
.....
.....
#...#";
        assert_eq!(read_contents(&a).1, 1);

        let b = ".#...
....#
.....
#....
...#.";
        assert_eq!(read_contents(&b).1, 1);

        let c = "..#..
.....
#...#
.....
..#..";
        assert_eq!(read_contents(&c).1, 1);

        let d = "....#..
.......
#......
.......
......#
.......
..#....";

        assert_eq!(read_contents(&d).1, 1);

        let e = "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#";

        assert_eq!(read_contents(&e).1, 6);

        let f = "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..";
        assert_eq!(read_contents(&f).1, 6);

        let g = "
#.###
.##.#
##.##
.#.#.
.##.#";
        assert_eq!(read_contents(&g).1, 5);

        let h = "#######
#######
#######
#######
#######
#######
#######";
        assert_eq!(read_contents(&h).1, 196);
    }
}
