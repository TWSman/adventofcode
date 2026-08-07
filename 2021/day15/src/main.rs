use clap::Parser;
use colored::Colorize;
use priority_queue::PriorityQueue;
use shared::Dir;
use shared::Vec2D;
use std::cmp::Reverse;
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
    // 2998 is correct
    println!("Part 2 answer is {}", res.1);
    let elapsed = start.elapsed();
    println!("Execution lasted {elapsed:.2?}");
}

#[derive(Debug, Clone)]
struct Grid {
    map: BTreeMap<Vec2D, i64>,
    top_left: Vec2D,
    bottom_right: Vec2D,
}

impl Grid {
    fn print_grid(&self, path: &BTreeSet<Vec2D>, alt_path: &BTreeSet<Vec2D>) {
        let min_x = self.top_left.x;
        let min_y = self.bottom_right.y;
        let max_x = self.bottom_right.x;
        let max_y = self.top_left.y;

        for y in (min_y..=max_y).rev() {
            for x in min_x..=max_x {
                let l = Vec2D { x, y };
                match self.map.get(&l) {
                    Some(risk) => {
                        if path.contains(&l) {
                            print!("{}", risk.to_string().red().on_black());
                        } else if alt_path.contains(&l) {
                            print!("{}", risk.to_string().blue().on_black());
                        } else {
                            print!("{}", risk.to_string().white().on_black());
                        }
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
                    let risk = c.to_digit(10).unwrap() as i64;

                    (Vec2D { x, y }, risk)
                })
            })
            .collect::<BTreeMap<Vec2D, i64>>();

        let min_x = map.keys().map(|v| v.x).min().unwrap();
        let max_x = map.keys().map(|v| v.x).max().unwrap();
        let min_y = map.keys().map(|v| v.y).min().unwrap();
        let max_y = map.keys().map(|v| v.y).max().unwrap();

        Self {
            map,
            top_left: Vec2D { x: min_x, y: max_y },
            bottom_right: Vec2D { x: max_x, y: min_y },
        }
    }
}

fn read_contents(cont: &str) -> (i64, i64) {
    let grid = Grid::new(cont);
    let part1 = get_part1(&grid, true);
    let part2 = get_part2(&grid, false);
    (part1, part2)
}

fn get_part2(grid: &Grid, save_path: bool) -> i64 {
    let dimension = grid.top_left - grid.bottom_right;
    let width = dimension.x.abs() + 1;
    let height = dimension.y.abs() + 1;

    assert_eq!(width, height);
    let mut new_grid = grid.clone();
    for (loc, risk) in grid.map.iter() {
        for i in 0..5 {
            for j in 0..5 {
                let new_risk = (risk + i + j - 1) % 9 + 1;
                let dx = Vec2D {
                    x: i * width,
                    y: -j * height,
                };
                let new_loc = *loc + dx;
                assert!(new_risk > 0);
                assert!(new_risk < 10);
                new_grid.map.insert(new_loc, new_risk);
            }
        }
    }
    let min_x = new_grid.map.keys().map(|v| v.x).min().unwrap();
    let max_x = new_grid.map.keys().map(|v| v.x).max().unwrap();
    let min_y = new_grid.map.keys().map(|v| v.y).min().unwrap();
    let max_y = new_grid.map.keys().map(|v| v.y).max().unwrap();
    new_grid.top_left = Vec2D { x: min_x, y: max_y };
    new_grid.bottom_right = Vec2D { x: max_x, y: min_y };
    get_part1(&new_grid, save_path)
}

#[derive(Debug, Clone, Eq, PartialEq, Hash)]
struct State {
    loc: Vec2D,
    risk: i64,
    path: BTreeSet<Vec2D>,
}

impl State {
    fn new(loc: Vec2D) -> Self {
        Self {
            path: BTreeSet::new(),
            loc,
            risk: 0,
        }
    }
}

fn get_part1(grid: &Grid, save_path: bool) -> i64 {
    let mut queue = PriorityQueue::new();
    let target = grid.bottom_right;
    let distance = target.manhattan(&grid.top_left);
    let mut min_distance = distance;
    let state = State::new(grid.top_left);
    let alt_path = if save_path {
        get_alt(grid).1
    } else {
        BTreeSet::new()
    };
    queue.push(state, Reverse(2 * distance));
    let mut seen = BTreeMap::new();
    let mut loop_count = 0;
    loop {
        if queue.is_empty() {
            break;
        }
        loop_count += 1;
        //let ((loc,total_risk), _prio) = queue.pop().unwrap();
        let (state, _prio) = queue.pop().unwrap();
        if state.loc == target {
            if save_path {
                grid.print_grid(&state.path, &alt_path);
            }
            //println!("Took {} loops", loop_count);
            return state.risk;
        }
        //if loop_count % 10_000 == 0 {
        //println!("Loop: {}", loop_count);
        //}
        for dir in [Dir::E, Dir::S, Dir::N, Dir::W] {
            let new_loc = state.loc + dir.get_dir_true_vec();
            let mut new_state = state.clone();
            new_state.loc = new_loc;
            match grid.map.get(&new_loc) {
                None => continue,
                Some(risk) => {
                    new_state.risk = state.risk + risk;
                    let distance = target.manhattan(&new_loc);
                    if save_path {
                        new_state.path.insert(new_loc);
                    }
                    if distance < min_distance {
                        //println!("New closest point: {:?} {}, queue length: {}, loops: {}", new_loc, distance, queue.len(), loop_count);
                        min_distance = distance;
                    }

                    if let Some(tmp) = seen.get(&new_loc)
                        && *tmp <= new_state.risk
                    {
                        // Already visited this node but through a better or equal path
                        continue;
                    }
                    seen.insert(new_loc, new_state.risk);
                    let prio = Reverse(2 * distance + new_state.risk);
                    queue.push(new_state, prio);
                    //queue.push((new_loc, new_state.risk), Reverse(2 * distance + new_state.risk));
                }
            }
        }
    }
    0
}

fn get_alt(grid: &Grid) -> (i64, BTreeSet<Vec2D>) {
    // Find the path where only westward and southward movements are allowed
    let mut totals = BTreeMap::new();
    let mut directions = BTreeMap::new();
    let start = grid.top_left;
    totals.insert(start, 0);
    let end = grid.bottom_right;
    let tot = start.manhattan(&end);
    for k in 1..=tot {
        for i in 0..=k {
            let j = k - i;
            let loc = Vec2D { x: i, y: -j };
            if let Some(risk) = grid.map.get(&loc) {
                if i == 0 {
                    totals.insert(
                        loc,
                        risk + totals.get(&(loc + Vec2D { x: 0, y: 1 })).unwrap(),
                    );
                    directions.insert(loc, Dir::N);
                } else if j == 0 {
                    totals.insert(
                        loc,
                        risk + totals.get(&(loc + Vec2D { x: -1, y: 0 })).unwrap(),
                    );
                    directions.insert(loc, Dir::W);
                } else {
                    let left = totals.get(&(loc + Vec2D { x: -1, y: 0 })).unwrap();
                    let top = totals.get(&(loc + Vec2D { x: 0, y: 1 })).unwrap();
                    if left < top {
                        directions.insert(loc, Dir::W);
                    } else {
                        directions.insert(loc, Dir::N);
                    }
                    totals.insert(loc, risk + left.min(top));
                }
            } else {
                continue;
            }
        }
    }
    let mut path = BTreeSet::new();
    let mut loc = end;
    loop {
        path.insert(loc);
        if loc == start {
            break;
        }
        if let Some(direction) = directions.get(&loc) {
            loc = loc + direction.get_dir_true_vec();
        } else {
            dbg!(&loc);
            panic!();
        }
    }
    (*totals.get(&end).unwrap_or(&0), path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1() {
        let a = "1163751742
1381373672
2136511328
3694931569
7463417111
1319128137
1359912421
3125421639
1293138521
2311944581";
        assert_eq!(read_contents(&a).0, 40);
    }

    #[test]
    fn part2() {
        let a = "1163751742
1381373672
2136511328
3694931569
7463417111
1319128137
1359912421
3125421639
1293138521
2311944581";
        assert_eq!(read_contents(&a).1, 315);
    }
}
