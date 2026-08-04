use clap::Parser;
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
    println!("Part 1 answer is {}", res.0);
    println!("Part 2 answer is {}", res.1);
    let elapsed = start.elapsed();
    println!("Execution lasted {elapsed:.2?}");
}

fn read_map(cont: &str) -> BTreeMap<Vec2D, u32> {
    let points: BTreeMap<Vec2D, u32> = cont
        .lines()
        .enumerate()
        .flat_map(|(i, ln)| {
            let y = -i64::try_from(i).unwrap();
            ln.chars().enumerate().map(move |(j, c)| {
                let x = i64::try_from(j).unwrap();
                let h = c.to_digit(10).unwrap();
                (Vec2D { x, y }, h)
            })
        })
        .collect::<BTreeMap<Vec2D, u32>>();
    points
}

fn read_contents(cont: &str) -> (i64, i64) {
    let map = read_map(cont);
    let (part1, low_points) = get_part1(&map);
    let part2 = get_part2(&map, &low_points);
    (part1, part2)
}

fn get_part1(map: &BTreeMap<Vec2D, u32>) -> (i64, Vec<Vec2D>) {
    let mut answer = 0;
    let mut low_points = Vec::new();
    for (loc, point) in map.iter() {
        let mut valid = true;
        for dir in [Dir::N, Dir::S, Dir::E, Dir::W] {
            if map.get(&(*loc + dir.get_dir_true_vec())).unwrap_or(&10) <= point {
                valid = false;
                break;
            }
        }
        if valid {
            answer += point + 1;
            low_points.push(*loc);
        }
    }
    (answer as i64, low_points)
}

fn get_part2(map: &BTreeMap<Vec2D, u32>, low_points: &[Vec2D]) -> i64 {
    let mut basin_sizes: BTreeMap<Vec2D, usize> = BTreeMap::new();
    for low_point in low_points {
        let mut basin = BTreeSet::new();
        basin.insert(*low_point);
        let mut heads = vec![*low_point];
        loop {
            if heads.is_empty() {
                break;
            }
            let head = heads.pop().unwrap();
            let height = map.get(&head).unwrap();
            for dir in [Dir::N, Dir::S, Dir::E, Dir::W] {
                let new_loc = head + dir.get_dir_true_vec();
                if basin.contains(&new_loc) {
                    continue;
                }
                let other_height = map.get(&new_loc);
                if other_height.is_none() {
                    continue;
                }
                if other_height == Some(&9) {
                    continue;
                }
                if other_height.unwrap() < height {
                    continue;
                }
                basin.insert(new_loc);
                heads.push(new_loc);
            }
        }
        basin_sizes.insert(*low_point, basin.len());
    }
    let mut vec = Vec::new();
    for s in basin_sizes.values() {
        vec.push(s);
    }
    vec.sort();
    vec.reverse();
    (vec[0] * vec[1] * vec[2]) as i64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1() {
        let a = "2199943210
3987894921
9856789892
8767896789
9899965678";
        assert_eq!(read_contents(&a).0, 15);
    }

    #[test]
    fn part2() {
        let a = "2199943210
3987894921
9856789892
8767896789
9899965678";
        assert_eq!(read_contents(&a).1, 1134);
    }
}
