use clap::Parser;
use colored::Colorize;
use shared::Vec2D;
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

#[derive(Debug, Clone, Copy)]
struct Area {
    corner1: Vec2D,
    corner2: Vec2D,
}

impl Area {
    fn new(ln: &str) -> Self {
        let (_, res) = ln.split_once(": ").unwrap();
        let (x, y) = res.split_once(", ").unwrap();
        let xx = x[2..].split_once("..").unwrap();
        let yy = y[2..].split_once("..").unwrap();
        dbg!(&res);
        let s = Self {
            corner1: Vec2D {
                x: xx.0.parse::<i64>().unwrap(),
                y: yy.0.parse::<i64>().unwrap(),
            },
            corner2: Vec2D {
                x: xx.1.parse::<i64>().unwrap(),
                y: yy.1.parse::<i64>().unwrap(),
            },
        };
        assert!(s.corner1.x < s.corner2.x);
        assert!(s.corner1.y < s.corner2.y);
        s
    }

    fn check_within(&self, vec: Vec2D) -> bool {
        (vec.x >= self.corner1.x)
            && (vec.x <= self.corner2.x)
            && (vec.y >= self.corner1.y)
            && (vec.y <= self.corner2.y)
    }
}

fn read_contents(cont: &str) -> (i64, i64) {
    let grid = Area::new(cont.trim());
    let part1 = get_part1(&grid).0;
    let part2 = get_part2(&grid);
    (part1, part2)
}

fn get_part1(area: &Area) -> (i64, i64) {
    // This only works if target area is below the starting point
    assert!(area.corner2.y < 0);

    // y trajectory is symmetric, i.e. At some point during falling the y coordinate will be 0, and
    // speed will be -v0 - 1, where v0 is the starting velocity
    // (step with speed = -v0 took the probe to y=0, and speed updates to -v0 - 1)
    // Thus next step will take the probe to -v0 - 1. This next step must be within the target area
    // i.e. we must have -v0 - 1 == area.corner1.y
    // v0 = -area.corner1.y - 1
    let v0 = -area.corner1.y - 1;

    // Top location will be the nth triangle number where n = v0
    // This happens when vy= 0, i.e. the total y distance has been 1 + 2 + 3 + 4 + ... + vy
    let top = v0 * (v0 + 1) / 2;
    (top, v0)
}

fn get_part2(area: &Area) -> i64 {
    let vy_max = get_part1(area).1;
    let vy_min = area.corner1.y;
    dbg!(&vy_min, vy_max);
    // For y velocity all values between (vy_min and vy_max should be valid)
    let dx = area.corner1.x;

    // vx_min is the speed where the probe just reaches the target area
    // Below this speed the probe falls short of the target
    let vx_min = 1 + (-1 + (1 + 8 * dx).isqrt()) / 2;
    // If x speed is higher than corner2.x, the probe will go past the target already
    // on the first step
    let vx_max = area.corner2.x;
    let potential_n = (vy_max - vy_min + 1) * (vx_max - vx_min + 1);
    dbg!(&potential_n);

    let mut tot = 0;
    for vy in vy_min..=vy_max {
        for vx in vx_min..=vx_max {
            if simulate2(Vec2D { x: vx, y: vy }, area) {
                tot += 1;
            }
        }
    }
    tot
}

struct State {
    v: Vec2D,
    loc: Vec2D,
}

impl State {
    fn new(v: Vec2D) -> Self {
        Self {
            v,
            loc: Vec2D { x: 0, y: 0 },
        }
    }

    fn evolve(&mut self) {
        self.loc = self.loc + self.v;
        self.v.y -= 1;
        if self.v.x > 0 {
            self.v.x -= 1;
        }
        if self.v.x < 0 {
            self.v.x += 1;
        }
    }
}

fn simulate2(v0: Vec2D, area: &Area) -> bool {
    let mut state = State::new(v0);
    for _ in 1.. {
        state.evolve();
        if area.check_within(state.loc) {
            return true;
        }
        if state.loc.y < area.corner1.y {
            return false;
        }
    }
    false
}

#[allow(dead_code)]
fn simulate(v0: Vec2D, area: &Area, t: i64) {
    let mut state = State::new(v0);
    for i in 1..=t {
        state.evolve();
        if area.check_within(state.loc) {
            println!(
                "{}",
                format!("t: {i}, loc: {}, v: {}", state.loc, state.v).green()
            );
        } else if state.loc.y == 0 || state.v.y == 0 {
            println!(
                "{}",
                format!("t: {i}, loc: {}, v: {}", state.loc, state.v).blue()
            );
        } else {
            println!(
                "{}",
                format!("t: {i}, loc: {}, v: {}", state.loc, state.v).red()
            );
        }
        if state.loc.y < area.corner1.y {
            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1() {
        let a = "target area: x=20..30, y=-10..-5";
        let area = Area::new(&a);

        assert!(area.check_within(Vec2D { x: 20, y: -10 }));
        assert!(area.check_within(Vec2D { x: 20, y: -5 }));
        assert!(area.check_within(Vec2D { x: 30, y: -10 }));
        assert!(area.check_within(Vec2D { x: 30, y: -5 }));

        assert!(!area.check_within(Vec2D { x: 19, y: -10 }));
        assert!(!area.check_within(Vec2D { x: 31, y: -10 }));
        assert!(!area.check_within(Vec2D { x: 20, y: -11 }));
        assert!(!area.check_within(Vec2D { x: 30, y: -4 }));

        assert!(!area.check_within(Vec2D { x: 21, y: -11 }));

        assert_eq!(read_contents(&a).0, 45);
    }

    #[test]
    fn part2() {
        let a = "target area: x=20..30, y=-10..-5";
        assert_eq!(read_contents(&a).1, 112);
    }
}
