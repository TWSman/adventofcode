use clap::Parser;
use colored::Colorize;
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
    println!("Part 2 answer is {:?}", res.1);
    let elapsed = start.elapsed();
    println!("Execution lasted {elapsed:.2?}");
}

fn read_contents(cont: &str) -> (usize, (isize, isize)) {
    let connections = read_connections(cont);

    let grid = build_grid(&connections);
    let part1 = get_part1(&grid);
    let part2 = get_part2(&grid);
    (part1, part2)
}

fn read_connections(cont: &str) -> BTreeMap<usize, Vec<usize>> {
    let mut connections: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for ln in cont.lines() {
        let (start, ends) = ln.split_once('-').unwrap();
        let start = start.parse::<usize>().unwrap();

        for end in ends.split(',') {
            let e = end.parse::<usize>().unwrap();
            connections.entry(start).or_default().push(e);
            connections.entry(e).or_default().push(start);
        }
    }
    connections
}

fn build_grid(connections: &BTreeMap<usize, Vec<usize>>) -> BTreeMap<(isize, isize), usize> {
    // Every possible connections seems to exist in the input data, for at least one of the lights
    // Thus we can categorise lights based on their number of connections to corners, sides and
    // centers
    let corners = connections
        .iter()
        .filter(|(_, i)| i.len() == 2)
        .collect::<BTreeMap<&usize, &Vec<usize>>>();

    let sides = connections
        .iter()
        .filter(|(_, i)| i.len() == 3)
        .collect::<BTreeMap<&usize, &Vec<usize>>>();
    let centers = connections
        .iter()
        .filter(|(_, i)| i.len() == 4)
        .collect::<BTreeMap<&usize, &Vec<usize>>>();
    println!("{} lights", connections.len());
    println!("{} side lights", sides.len());
    println!("{} center lights", centers.len());
    assert_eq!(
        connections.len(),
        sides.len() + centers.len() + corners.len()
    );
    let mut grid: BTreeMap<(isize, isize), usize> = BTreeMap::new();
    let mut used: BTreeSet<usize> = BTreeSet::new();
    let top_corner = corners.iter().next().unwrap();

    grid.insert((0, 0), **top_corner.0);
    grid.insert((0, 1), top_corner.1[0]);
    grid.insert((1, 0), top_corner.1[1]);

    used.insert(**top_corner.0);
    used.insert(top_corner.1[0]);
    used.insert(top_corner.1[1]);
    print_grid(&grid, None);

    let mut open_coords: Vec<(isize, isize)> = Vec::new();
    open_coords.push((0, 2));
    open_coords.push((2, 0));
    // Start by filling in sides
    loop {
        if open_coords.is_empty() {
            break;
        }
        let (x, y) = open_coords.pop().unwrap();
        let (prev_light, vert) = grid
            .get(&(x - 1, y))
            .map_or_else(|| (*grid.get(&(x, y - 1)).unwrap(), true), |x| (*x, false));

        let candidates_side = connections
            .get(&prev_light)
            .unwrap()
            .iter()
            .filter(|c| !used.contains(c) && sides.contains_key(c))
            .copied()
            .collect::<BTreeSet<usize>>();

        assert!(candidates_side.len() <= 1);
        if candidates_side.len() == 1 {
            let light = *candidates_side.iter().next().unwrap();
            used.insert(light);
            grid.insert((x, y), light);
            if vert {
                open_coords.push((x, y + 1));
            } else {
                open_coords.push((x + 1, y));
            }
        }

        let candidates_corner = connections
            .get(&prev_light)
            .unwrap()
            .iter()
            .filter(|c| !used.contains(c) && corners.contains_key(c))
            .copied()
            .collect::<BTreeSet<usize>>();

        assert!(candidates_corner.len() <= 1);
        if candidates_corner.len() == 1 {
            let light = *candidates_corner.iter().next().unwrap();
            used.insert(light);
            grid.insert((x, y), light);
            if x == 0 || y == 0 {
                if vert {
                    open_coords.push((x + 1, y));
                } else {
                    open_coords.push((x, y + 1));
                }
            }
        }
    }
    let max_x = grid.keys().map(|v| v.0).max().unwrap();
    let max_y = grid.keys().map(|v| v.1).max().unwrap();

    // Then fill in the rest
    // By going in order, every location will have at least 2 existing neighbors
    // This will exactly determine the light
    for y in 1..max_y {
        for x in 1..max_x {
            if grid.contains_key(&(x, y)) {
                continue;
            }
            let light_top = grid.get(&(x, y - 1)).unwrap();
            // All other connections of the top ligh should be used
            let new_light = *connections
                .get(light_top)
                .unwrap()
                .iter()
                .find(|c| !used.contains(c))
                .unwrap();
            grid.insert((x, y), new_light);
            used.insert(new_light);
            print_grid(&grid, Some(10));
        }
    }
    grid
}

fn get_part1(grid: &BTreeMap<(isize, isize), usize>) -> usize {
    let max_x = grid.keys().map(|v| v.0).max().unwrap();
    let max_y = grid.keys().map(|v| v.1).max().unwrap();
    let center_x = max_x / 2;
    let center_y = max_y / 2;
    print_grid(grid, Some(10));
    dbg!(&max_x);
    dbg!(&max_y);
    dbg!(&center_x);
    dbg!(&center_y);
    *grid.get(&(center_x, center_y)).unwrap()
}

fn get_part2(grid: &BTreeMap<(isize, isize), usize>) -> (isize, isize) {
    let targets: [(isize, isize); 3] = if grid.len() == 9 {
        println!("Testing mode");
        [(11, 20), (10, 22), (12, 20)]
    } else {
        [(47, 30), (29, 59), (56, 35)]
    };
    let grid_inv = grid.iter().map(|(k, v)| (v, k)).collect::<BTreeMap<_, _>>();

    // First set ligth #1 to (0,0)
    let coord1 = grid_inv.get(&1).unwrap();

    let mut trans = grid_inv
        .iter()
        .map(|(k, v)| (**k, (v.0 - coord1.0, v.1 - coord1.1)))
        .collect::<BTreeMap<usize, (isize, isize)>>();

    let target2_2 = (targets[1].0 - targets[0].0, targets[1].1 - targets[0].1);
    let coord2 = trans.get(&2).unwrap();

    // Check that the difference is not symmetrical
    assert!(coord2.0.abs() != coord2.1.abs());

    if coord2.0.abs() == target2_2.1.abs() {
        println!("Transpose");
        trans = trans
            .iter()
            .map(|(k, v)| (*k, (v.1, v.0)))
            .collect::<BTreeMap<usize, (isize, isize)>>();
    }

    let coord2 = *trans.get(&2).unwrap();

    if coord2.0 != target2_2.0 {
        println!("Flip X");
        trans = trans
            .iter()
            .map(|(k, v)| (*k, (-v.0, v.1)))
            .collect::<BTreeMap<usize, (isize, isize)>>();
    }

    if coord2.1 != target2_2.1 {
        println!("Flip Y");
        trans = trans
            .iter()
            .map(|(k, v)| (*k, (v.0, -v.1)))
            .collect::<BTreeMap<usize, (isize, isize)>>();
    }

    // At this point the orientation should be correct
    let coord2 = *trans.get(&2).unwrap();
    assert_eq!(coord2, target2_2);

    // Just double check that Light #3 is also at the correct relative position
    let target3_2 = (targets[2].0 - targets[0].0, targets[2].1 - targets[0].1);
    let coord3 = *trans.get(&3).unwrap();
    assert_eq!(coord3, target3_2);

    // Move grid to correct location
    let final_grid = trans
        .iter()
        .map(|(k, v)| (*k, (v.0 + targets[0].0, v.1 + targets[0].1)))
        .collect::<BTreeMap<usize, (isize, isize)>>();

    // Double check that all lights are at the correct positions
    let coord1 = *final_grid.get(&1).unwrap();
    let coord2 = *final_grid.get(&2).unwrap();
    let coord3 = *final_grid.get(&3).unwrap();
    assert_eq!(coord1, targets[0]);
    assert_eq!(coord2, targets[1]);
    assert_eq!(coord3, targets[2]);

    if grid.len() == 9 {
        *final_grid.get(&7).unwrap()
    } else {
        *final_grid.get(&2026).unwrap()
    }
}

fn print_grid(grid: &BTreeMap<(isize, isize), usize>, limit: Option<isize>) {
    let min_x = grid.keys().map(|v| v.0).min().unwrap();
    let mut max_x = grid.keys().map(|v| v.0).max().unwrap();
    let min_y = grid.keys().map(|v| v.1).min().unwrap();
    let mut max_y = grid.keys().map(|v| v.1).max().unwrap();

    if let Some(l) = limit {
        max_x = max_x.min(l);
        max_y = max_y.min(l);
    }

    for y in min_y..=max_y {
        for x in min_x..=max_x {
            match grid.get(&(x, y)) {
                Some(c) => {
                    print!("{}", format!("{c:^5}").to_string().blue().on_white());
                }
                None => {
                    print!("{}", " ... ".black().on_white());
                }
            }
            if x != max_x {
                print!("{}", "-".black().on_white());
            }
        }
        println!();
    }
    println!();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1() {
        let a = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";
        assert_eq!(read_contents(&a).0, 6);
    }

    #[test]
    fn part2() {
        let a = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";
        assert_eq!(read_contents(&a).1, (12, 22));
    }
}
