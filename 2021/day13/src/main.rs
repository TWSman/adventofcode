use clap::Parser;
use colored::Colorize;
use shared::Vec2D;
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
    println!("Part 2 answer is: ");
    print_grid(&res.1);
    let elapsed = start.elapsed();
    println!("Execution lasted {elapsed:.2?}");
}

struct Fold {
    axis: char,
    coord: i64,
}

fn read_map(cont: &str) -> (BTreeSet<Vec2D>, Vec<Fold>) {
    let mut dots: BTreeSet<Vec2D> = BTreeSet::new();
    let mut folds = Vec::new();
    for line in cont.lines() {
        if line.starts_with("fold") {
            let line = &line[11..];
            let (axis, coord) = line.split_once('=').unwrap();
            let coord = coord.parse::<i64>().unwrap();
            let axis = axis.chars().next().unwrap();
            folds.push(Fold { axis, coord });
        } else if !line.is_empty() {
            dots.insert(Vec2D::from_string(line));
        }
    }
    (dots, folds)
}

fn print_grid(map: &BTreeSet<Vec2D>) {
    let max_x = map.iter().map(|v| v.x).max().unwrap().min(50);
    let max_y = map.iter().map(|v| v.y).max().unwrap().min(50);
    for y in 0..=max_y {
        for x in 0..=max_x {
            let l = Vec2D { x, y };
            if map.contains(&l) {
                print!("{}", "#".to_string().white().on_white());
            } else {
                print!("{}", '.'.to_string().black().on_black());
            }
        }
        println!();
    }
    println!();
}

fn read_contents(cont: &str) -> (i64, BTreeSet<Vec2D>) {
    let (map, folds) = read_map(cont);
    // In part1 we should only do the first fold and count the number of remaining dots
    let part1 = perform_folds(&map, &folds[..1]).len() as i64;
    let part2 = perform_folds(&map, &folds);
    (part1, part2)
}

fn perform_folds(dots: &BTreeSet<Vec2D>, folds: &[Fold]) -> BTreeSet<Vec2D> {
    let mut dots = dots.clone();
    for fold in folds {
        let mut new_dots = BTreeSet::new();
        if fold.axis == 'x' {
            for dot in &dots {
                if dot.x < fold.coord {
                    new_dots.insert(*dot);
                } else {
                    let dx = dot.x - fold.coord;
                    assert!(dx != 0);
                    let new_x = fold.coord - dx;
                    new_dots.insert(Vec2D { x: new_x, y: dot.y });
                }
            }
        } else {
            for dot in &dots {
                if dot.y < fold.coord {
                    new_dots.insert(*dot);
                } else {
                    let dy = dot.y - fold.coord;
                    assert!(dy != 0);
                    let new_y = fold.coord - dy;
                    new_dots.insert(Vec2D { x: dot.x, y: new_y });
                }
            }
        }
        dots = new_dots;
    }
    dots
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1() {
        let a = "6,10
0,14
9,10
0,3
10,4
4,11
6,0
6,12
4,1
0,13
10,12
3,4
3,0
8,4
1,10
2,14
8,10
9,0

fold along y=7
fold along x=5";
        assert_eq!(read_contents(&a).0, 17);
    }

    #[test]
    fn part2() {}
}
