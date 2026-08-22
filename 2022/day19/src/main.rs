use clap::Parser;
use colored::Colorize;
use priority_queue::PriorityQueue;
use regex::Regex;
use std::fs;
use std::time::Instant;
use strum::IntoEnumIterator;
use strum_macros::EnumIter;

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
    println!("Execution lasted {:.2?}", elapsed);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, EnumIter)]
enum Action {
    BuildGeode,
    BuildObsidian,
    BuildClay,
    BuildOre,
    Wait,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, Hash)]
struct Cost {
    ore: i32,
    clay: i32,
    obsidian: i32,
}

#[derive(Debug)]
struct Blueprint {
    // Robot costs
    ore: Cost,
    clay: Cost,
    obsidian: Cost,
    geode: Cost,
    id: i64,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct State {
    time: i32,
    ore: i32,
    clay: i32,
    obsidian: i32,
    geode: i32,
    ore_robots: i32,
    clay_robots: i32,
    obsidian_robots: i32,
    geode_robots: i32,
    last_ore_bought: i32,
    last_clay_bought: i32,
    last_obsidian_bought: i32,
    last_geode_bought: i32,
    time_limit: i32,
}

impl State {
    fn can_afford(&self, cost: &Cost) -> bool {
        self.ore >= cost.ore && self.clay >= cost.clay && self.obsidian >= cost.obsidian
    }

    fn get_prio(&self) -> i64 {
        let t_rem = 24 - self.time;
        t_rem as i64 + (self.geode + t_rem * self.geode_robots) as i64
    }

    fn can_afford_action(&self, action: Action, blueprint: &Blueprint) -> bool {
        match action {
            Action::BuildGeode => self.can_afford(&blueprint.geode),
            Action::BuildObsidian => self.can_afford(&blueprint.obsidian),
            Action::BuildClay => self.can_afford(&blueprint.clay),
            Action::BuildOre => self.can_afford(&blueprint.ore),
            Action::Wait => true,
        }
    }

    fn get_options(&self, blueprint: &Blueprint) -> Vec<(Action, f64)> {
        let mut options = Vec::new();
        for action in Action::iter() {
            if self.can_afford_action(action, blueprint) {
                match action {
                    // These extra criteria seem to work
                    // If we have at least two options to build (probably ore + something else), don't wait
                    Action::Wait if options.len() > 1 => continue,
                    // Don't build ore robots too late
                    Action::BuildOre if self.time_limit - self.time < 15 => continue,
                    // Don't build ore robots if we already have enough
                    Action::BuildOre if self.ore_robots > 3 => continue,
                    // Don't build clay robots too late
                    Action::BuildClay if self.time_limit - self.time < 8 => continue,
                    // Don't build obsidian robots too late
                    Action::BuildObsidian if self.time_limit - self.time < 3 => continue,
                    _ => {}
                }
                options.push((action, 0.0));
                if action == Action::BuildGeode {
                    // If we can build a geode robot, ignore other options
                    break;
                }
            }
        }
        options
    }

    fn perform_action(&mut self, action: Action, blueprint: &Blueprint) {
        assert!(self.can_afford_action(action, blueprint));
        self.forward();
        match action {
            Action::BuildGeode => {
                self.build(blueprint.geode);
                self.geode_robots += 1;
                self.last_geode_bought = self.time;
            }
            Action::BuildObsidian => {
                self.build(blueprint.obsidian);
                self.obsidian_robots += 1;
                self.last_obsidian_bought = self.time;
            }
            Action::BuildClay => {
                self.build(blueprint.clay);
                self.clay_robots += 1;
                self.last_clay_bought = self.time;
            }
            Action::BuildOre => {
                self.build(blueprint.ore);
                self.ore_robots += 1;
                self.last_ore_bought = self.time;
            }
            Action::Wait => {
                // Do nothing
            }
        }
    }

    fn forward(&mut self) {
        self.time += 1;
        self.ore += self.ore_robots;
        self.clay += self.clay_robots;
        self.obsidian += self.obsidian_robots;
        self.geode += self.geode_robots;
    }

    fn build(&mut self, cost: Cost) {
        //dbg!(&cost);
        assert!(self.can_afford(&cost));
        self.ore -= cost.ore;
        self.clay -= cost.clay;
        self.obsidian -= cost.obsidian;
    }

    fn new(time_limit: i32) -> Self {
        Self {
            time_limit,
            time: 0,
            ore: 0,
            clay: 0,
            obsidian: 0,
            geode: 0,
            ore_robots: 1, // We start with one ore robot
            clay_robots: 0,
            obsidian_robots: 0,
            geode_robots: 0,
            last_ore_bought: 0,
            last_clay_bought: 0,
            last_obsidian_bought: 0,
            last_geode_bought: 0,
        }
    }
}

impl Blueprint {
    fn new(ln: &str) -> Self {
        let (a, b) = ln.split_once(":").unwrap();
        let re_cost = Regex::new(r"([0-9]+) (\w*)").unwrap();

        let id = a.split_whitespace().nth(1).unwrap().parse().unwrap();

        let mut bp = Self {
            // Default costs from the first example
            ore: Cost {
                ore: 4,
                clay: 0,
                obsidian: 0,
            },
            clay: Cost {
                ore: 2,
                clay: 0,
                obsidian: 0,
            },
            obsidian: Cost {
                ore: 3,
                clay: 14,
                obsidian: 0,
            },
            geode: Cost {
                ore: 2,
                clay: 0,
                obsidian: 7,
            },
            id,
        };
        let re = Regex::new(r"Each (\w*) robot costs ([0-9\w ]*)\.").unwrap();

        for res in re.captures_iter(b) {
            let robot = &res[1];
            let costs = &res[2];
            let mut cost = Cost::new();

            for res_cost in re_cost.captures_iter(costs) {
                match &res_cost[2] {
                    "ore" => {
                        cost.ore = res_cost[1].parse().unwrap();
                    }
                    "clay" => {
                        cost.clay = res_cost[1].parse().unwrap();
                    }
                    "obsidian" => {
                        cost.obsidian = res_cost[1].parse().unwrap();
                    }
                    _ => {
                        dbg!(&res_cost);
                        panic!("Unknown cost")
                    }
                }
            }

            match robot {
                "ore" => {
                    bp.ore = cost;
                }
                "clay" => {
                    bp.clay = cost;
                }
                "obsidian" => {
                    bp.obsidian = cost;
                }
                "geode" => {
                    bp.geode = cost;
                }
                _ => {
                    panic!("Unknown robot")
                }
            }
        }
        bp
    }

    #[allow(dead_code)]
    fn run_manual(&self, time_limit: i32) -> i32 {
        let mut state = State::new(time_limit);
        loop {
            //state.print(Some(self));
            println!("Choose option:");
            if state.time == time_limit {
                println!("Time limit reached. Final geode count: {}", state.geode);
                break state.geode;
            }
            for (i, action) in Action::iter().enumerate() {
                let out = match action {
                    Action::BuildGeode => {
                        format!(
                            "{}: Build Geode, ({} ore and {} obsidian)",
                            i + 1,
                            self.geode.ore,
                            self.geode.obsidian
                        )
                    }
                    Action::BuildOre => {
                        format!("{}: Build Ore, ({} ore)", i + 1, self.ore.ore)
                    }
                    Action::BuildObsidian => {
                        format!(
                            "{}: Build Obsidian, ({} ore and {} clay)",
                            i + 1,
                            self.obsidian.ore,
                            self.obsidian.clay
                        )
                    }
                    Action::BuildClay => {
                        format!("{}: Build Clay, ({} ore)", i + 1, self.clay.ore)
                    }
                    Action::Wait => {
                        format!("{}: Wait", i + 1)
                    }
                };
                if state.can_afford_action(action, self) {
                    println!("{}", out.green());
                } else {
                    println!("{}", out.red());
                }
            }
            state.forward();
            let input = std::io::stdin().lines().next().unwrap().unwrap();
            //let action = options.iter().find(|opt| opt.0.to_string() == input).unwrap().1;
            match input.trim() {
                "1" => {
                    if state.can_afford_action(Action::BuildGeode, self) {
                        state.build(self.geode);
                        state.geode_robots += 1;
                    } else {
                        panic!("Cannot afford geode robot");
                    }
                }
                "2" => {
                    if state.can_afford_action(Action::BuildObsidian, self) {
                        state.build(self.obsidian);
                        state.obsidian_robots += 1;
                    } else {
                        panic!("Cannot afford obsidian robot");
                    }
                }
                "3" => {
                    if state.can_afford_action(Action::BuildClay, self) {
                        state.build(self.clay);
                        state.clay_robots += 1;
                    } else {
                        panic!("Cannot afford clay robot");
                    }
                }
                "4" => {
                    if state.can_afford_action(Action::BuildOre, self) {
                        state.build(self.ore);
                        state.ore_robots += 1;
                    } else {
                        panic!("Cannot afford ore robot");
                    }
                }
                _ => continue,
            }
        }
    }

    fn quality_level(&self, max_time: i32) -> i64 {
        // Quality level is needed for part 1 answer
        // Quality level is the product of geode count and blueprint ID
        let geodes = self.get_geodes(max_time);
        println!(
            "Blueprint {}: Geodes: {}, Quality level: {}",
            self.id,
            geodes,
            self.id * geodes as i64
        );
        self.id * geodes as i64
    }

    fn get_geodes(&self, time_limit: i32) -> i32 {
        let mut queue: PriorityQueue<State, i64> = PriorityQueue::new();
        let start_state = State::new(time_limit);
        queue.push(start_state, 0);

        let mut max_geodes: i32 = 0;
        let mut max_time: i32 = 0;
        let mut loop_count = 0;

        let mut hopeless_count = 0;
        loop {
            if queue.is_empty() {
                break;
            }
            let (state, _prio) = queue.pop().unwrap();
            max_time = max_time.max(state.time);
            loop_count += 1;
            if loop_count % 1_000_000 == 0 {
                println!(
                    "Loop: {:08}, reached time: {:02}, geode max: {}, Queue length: {:06}, hopeless count: {hopeless_count}",
                    loop_count,
                    max_time,
                    max_geodes,
                    queue.len()
                );
            }

            if state.time > time_limit - 8 && state.obsidian_robots == 0 {
                hopeless_count += 1;
                continue;
            }

            if state.time > time_limit - 12 && state.clay_robots == 0 {
                hopeless_count += 1;
                continue;
            }

            if state.time == time_limit - 1 {
                // Reached time limit
                let mut new_head = state.clone();
                new_head.forward();
                if new_head.geode > max_geodes {
                    max_geodes = new_head.geode;
                }
                continue;
            }

            if state.time > time_limit {
                panic!();
            }

            for (action, _) in state.get_options(self) {
                let mut new_head = state.clone();
                new_head.perform_action(action, self);
                //new_head.history.push(action);
                let prio = new_head.get_prio();
                queue.push(new_head, prio);
            }
        }
        max_geodes
    }
}

impl Cost {
    fn new() -> Self {
        Self {
            ore: 0,
            clay: 0,
            obsidian: 0,
        }
    }
}

fn get_blueprints(cont: &str) -> Vec<Blueprint> {
    cont.lines().map(Blueprint::new).collect()
}

fn read_contents(cont: &str) -> (i64, i64) {
    let blueprints = get_blueprints(cont);
    let part1 = get_part1(&blueprints);
    let part2 = get_part2(&blueprints);
    (part1, part2)
}

fn get_part1(blueprints: &[Blueprint]) -> i64 {
    println!("Get part1: ");
    // In Part we calculate the sum of quality levels
    blueprints.iter().map(|bp| bp.quality_level(24)).sum()
}

fn get_part2(blueprints: &[Blueprint]) -> i64 {
    println!("Get part2: ");
    let max_time = 32;
    blueprints
        .iter()
        .take(3)
        .map(|bp| {
            let geodes = bp.get_geodes(max_time) as i64;
            println!(
                "Blueprint {}: Geodes: {}, Product: {}",
                bp.id,
                geodes,
                geodes * bp.id
            );
            geodes
        })
        .product()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1() {
        let a ="Blueprint 1: Each ore robot costs 4 ore. Each clay robot costs 2 ore. Each obsidian robot costs 3 ore and 14 clay. Each geode robot costs 2 ore and 7 obsidian.
Blueprint 2: Each ore robot costs 2 ore. Each clay robot costs 3 ore. Each obsidian robot costs 3 ore and 8 clay. Each geode robot costs 3 ore and 12 obsidian.";

        let blueprints = get_blueprints(a);

        //let optimal2 = vec![
        //    // Optimal strategy for the default robot
        //    Action::Wait,
        //    Action::Wait,
        //    Action::BuildOre,
        //    Action::Wait,
        //    Action::BuildOre,
        //    Action::BuildClay,
        //    Action::BuildClay,
        //    Action::BuildClay,
        //    Action::BuildClay,
        //    Action::BuildClay,
        //    Action::BuildObsidian,
        //    Action::BuildClay,
        //    Action::BuildObsidian,
        //    Action::BuildObsidian,
        //    Action::BuildObsidian,
        //    Action::Wait,
        //    Action::BuildObsidian,
        //    Action::BuildGeode,
        //    Action::BuildObsidian,
        //    Action::BuildGeode,
        //    Action::BuildObsidian,
        //    Action::BuildGeode,
        //    Action::BuildObsidian,
        //    Action::Wait,
        //];

        //let optimal1 = [
        //    Action::Wait,          // 1
        //    Action::Wait,          // 2
        //    Action::BuildClay,     // 3
        //    Action::Wait,          // 4
        //    Action::BuildClay,     // 5
        //    Action::Wait,          // 6
        //    Action::BuildClay,     // 7
        //    Action::Wait,          // 8
        //    Action::Wait,          // 9
        //    Action::Wait,          // 10
        //    Action::BuildObsidian, // 11
        //    Action::BuildClay,     // 12
        //    Action::Wait,          // 13
        //    Action::Wait,          // 14
        //    Action::BuildObsidian, // 15
        //    Action::Wait,          // 16
        //    Action::Wait,          // 17
        //    Action::BuildGeode,    // 18
        //    Action::Wait,          // 19
        //    Action::Wait,          // 20
        //    Action::BuildGeode,    // 21
        //    Action::Wait,          // 22
        //    Action::Wait,          // 23
        //    Action::Wait,          // 24
        //];

        assert_eq!(blueprints[0].get_geodes(24), 9);
        assert_eq!(blueprints[1].get_geodes(24), 12);

        //assert_eq!(read_contents(&a).0, 33);
    }

    #[test]
    fn part2() {
        let a ="Blueprint 1: Each ore robot costs 4 ore. Each clay robot costs 2 ore. Each obsidian robot costs 3 ore and 14 clay. Each geode robot costs 2 ore and 7 obsidian.
Blueprint 2: Each ore robot costs 2 ore. Each clay robot costs 3 ore. Each obsidian robot costs 3 ore and 8 clay. Each geode robot costs 3 ore and 12 obsidian.";

        let blueprints = get_blueprints(a);

        assert_eq!(blueprints[0].get_geodes(32), 56);
        assert_eq!(blueprints[1].get_geodes(32), 62);
    }

    #[test]
    fn test_true_input() {
        // Answers to my input. Test against these while finding optimizations
        const INPUT_GEODES: [(i32, i32); 30] = [
            (1, 3),
            (2, 13),
            (3, 0),
            (4, 0),
            (5, 0),
            (6, 10),
            (7, 0),
            (8, 7),
            (9, 0),
            (10, 2),
            (11, 0),
            (12, 0),
            (13, 1),
            (14, 12),
            (15, 1),
            (16, 0),
            (17, 0),
            (18, 0),
            (19, 0),
            (20, 0),
            (21, 7),
            (22, 1),
            (23, 0),
            (24, 15),
            (25, 1),
            (26, 3),
            (27, 8),
            (28, 1),
            (29, 1),
            (30, 3),
        ];
        let contents =
            fs::read_to_string("input.txt").expect("Should have been able to read the file");
        let blueprints = get_blueprints(&contents);
        for (i, bp) in blueprints.iter().enumerate() {
            let geodes = bp.get_geodes(24);
            dbg!(INPUT_GEODES[i]);
            assert_eq!(bp.id as i32, INPUT_GEODES[i].0);
            assert_eq!(geodes, INPUT_GEODES[i].1);
        }
    }
}
