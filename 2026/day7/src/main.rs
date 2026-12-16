use clap::Parser;
use shared::Vec2D;
use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::collections::VecDeque;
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
    println!("Part 1 answer is {:?}", res.0);
    println!("Part 2 answer is {:?}", res.1);
    let elapsed = start.elapsed();
    println!("Execution lasted {elapsed:.2?}");
}

fn read_contents(cont: &str) -> ((i64, i64), (i64, i64)) {
    let mut connections = cont.lines().map(Conn::new).collect::<Vec<(String, Conn)>>();
    println!("Originally: {} connections", connections.len());
    let mut inverted = Vec::new();

    // For each A = B + v connection add the inverted
    // B = A + (-v)
    // This helps finding duplicates since sometimes the same connection is defined both inverted
    // and with another name
    for (n, c) in &connections {
        if let Conn::Diff(v, a) = c {
            let v2 = *v * -1;
            inverted.push((a.clone(), Conn::Diff(v2, n.clone())));
        }
    }
    //println!("{} inverted connections", inverted.len());
    connections.extend(inverted);

    for _ in 0..3 {
        // Look for nodes which appear under multiple names. Relabel all of these nods
        // Three iterations seems to be enough to catch all of them
        // Not actually necessary for the final solve but reduces the number of steps needed
        connections = rename_connections(&connections);
    }
    println!("After filtering: {} connections", connections.len());

    let mut extended = Vec::new();
    // Add the inversion of Between connections
    // This ensures that every node has a Z = ...
    // connection
    for (ln, c) in &connections {
        if let Conn::Between(a, b) = c {
            extended.push((a.clone(), Conn::Extended(ln.clone(), b.clone())));
            extended.push((b.clone(), Conn::Extended(ln.clone(), a.clone())));
        }
    }

    println!("{} extended connections", extended.len());
    connections.extend(extended);

    let mut solver = Solver::new(&connections);
    let part1 = get_part1(&mut solver);
    let part2 = get_part2(&mut solver);
    (part1, part2)
}

#[derive(Debug, Clone, Eq, PartialEq, Ord, PartialOrd)]
enum Conn {
    Coord(Vec2D),
    Diff(Vec2D, String),
    Between(String, String),
    Extended(String, String),
    // If A is between B and C, then C is an extension of A,B
    // i.e. A = (B + C) / 2
    // => C = 2 * A - B
    // => B = 2 * A - C
}

impl Conn {
    fn new(ln: &str) -> (String, Self) {
        let (a, b) = ln.split_once(" is ").unwrap();
        let name = a.trim();
        let parts = b.split_whitespace().collect::<Vec<_>>();
        let conn = match parts[0] {
            "between" => Self::Between(parts[1].to_string(), parts[3].to_string()),
            "at" => Self::Coord(Vec2D::from_string(parts[1])),
            _ => Self::Diff(Vec2D::from_string(parts[0]), parts[2].to_string()),
        };
        (name.to_string(), conn)
    }

    fn as_eq(&self) -> String {
        match self {
            Conn::Coord(x) => format!("= {x}"),
            Conn::Diff(v, s) => format!("= {s} + {v}"),
            Conn::Between(a, b) => format!("= 0.5 * ({a} + {b})"),
            Conn::Extended(a, b) => format!("= (2 * {a} - {b})"),
        }
    }

    #[allow(dead_code)]
    fn is_ordered(&self, name: &str) -> bool {
        // Name should be the last one alphabetically
        match self {
            Self::Coord(_) => true,
            Self::Diff(_v, s) => name > s,
            Self::Between(a, b) => (name > a) && (a > b),
            Self::Extended(a, _b) => name > a,
        }
    }
}

#[derive(Debug)]
struct Solver {
    grid: BTreeMap<String, Vec2D>,
    conns: BTreeMap<String, Vec<Conn>>,
}

fn rename_connections(connections: &Vec<(String, Conn)>) -> Vec<(String, Conn)> {
    let mut new_connections: Vec<(String, Conn)> = Vec::new();
    // First find any nodes that have identical defitions
    let renames = find_renames(connections);
    let mut rename_map = BTreeMap::new();

    // Since 'renames' is a binary tree, the elements should in alphabetical order
    // Alternate names should also be in alphabetical order
    //
    // Thus by getting the last element, we will rename each node to have the name that
    // is last in alphabetical order
    for (name, alts) in &renames {
        let last = alts.iter().last().unwrap();
        if last > name {
            rename_map.insert(name, last.clone());
        }
    }
    dbg!(&rename_map);
    // Then go through all connections and rename nodes that are duplicates
    for (name, connection) in connections {
        let new_name = rename_map
            .get(name)
            .map_or_else(|| name.clone(), std::clone::Clone::clone);
        let new_conn = match connection {
            Conn::Diff(v, a) if rename_map.contains_key(&a) => {
                Conn::Diff(*v, rename_map.get(&a).unwrap().clone())
            }
            Conn::Between(a, b) => {
                let new_a = rename_map.get(&a).map_or(a, |s| s);
                let new_b = rename_map.get(&b).map_or(b, |s| s);
                if new_a > new_b {
                    Conn::Between(new_a.clone(), new_b.clone())
                } else {
                    Conn::Between(new_b.clone(), new_a.clone())
                }
            }
            Conn::Extended(_, _) => {
                panic!("No extended connections should exist at this point")
            }
            _ => connection.clone(),
        };
        let mut found = false;
        // Check if the connection with renamed nodes is identical to another connection already in
        // the list. If it is do not add this
        for (name2, conn2) in &new_connections {
            if *name2 == new_name && *conn2 == new_conn {
                found = true;
                break;
            }
        }
        if !found {
            new_connections.push((new_name.clone(), new_conn));
        }
    }
    new_connections
}

fn find_renames(connections: &Vec<(String, Conn)>) -> BTreeMap<String, BTreeSet<String>> {
    // Look for nodes that have identical definitions.
    let mut all_connections: BTreeMap<Conn, Vec<String>> = BTreeMap::new();
    let mut renames: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for (name1, c1) in connections {
        if all_connections.contains_key(c1) {
            for name2 in all_connections.get(c1).unwrap() {
                //println!("Found duplicate {c1:?} for {name1} with {name2}");
                renames
                    .entry(name2.clone())
                    .or_default()
                    .insert(name1.clone());
                renames
                    .entry(name1.clone())
                    .or_default()
                    .insert(name2.clone());
            }
        }
        for (name2, c2) in connections {
            if c1 == c2 {
                continue;
            }
            if name2 == name1 {
                match (c1, c2) {
                    (Conn::Between(a, b), Conn::Between(c, d)) => {
                        if a == c {
                            //println!("{b} and {d} are the same");
                            //dbg!(&name1, c1, name2, c2);
                            renames.entry(b.clone()).or_default().insert(d.clone());
                            renames.entry(d.clone()).or_default().insert(b.clone());
                        }
                        if a == d {
                            //println!("{b} and {c} are the same");
                            //dbg!(&name1, c1, name2, c2);
                            renames.entry(b.clone()).or_default().insert(c.clone());
                            renames.entry(c.clone()).or_default().insert(b.clone());
                        }
                        if b == c {
                            //println!("{a} and {d} are the same");
                            renames.entry(a.clone()).or_default().insert(d.clone());
                            renames.entry(d.clone()).or_default().insert(a.clone());
                            //dbg!(&name1, c1, name2, c2);
                        }
                        if b == d {
                            //println!("{a} and {c} are the same");
                            renames.entry(a.clone()).or_default().insert(c.clone());
                            renames.entry(c.clone()).or_default().insert(a.clone());
                            //dbg!(&name1, c1, name2, c2);
                        }
                        //println!();
                    }
                    (Conn::Diff(v_a, a), Conn::Diff(v_b, b)) if v_a == v_b => {
                        //println!("{a} and {b} are the same");
                        //dbg!(&name1, a, v_a, name2, b, v_b);
                        renames.entry(a.clone()).or_default().insert(b.clone());
                        renames.entry(b.clone()).or_default().insert(a.clone());
                    }
                    _ => {}
                }
            }
        }
        all_connections
            .entry(c1.clone())
            .or_default()
            .push(name1.clone());
    }

    // Make sure that all possible alternate names are included
    loop {
        let mut changes = false;
        //println!("New loop");
        let keys = renames.keys().cloned().collect::<Vec<_>>();
        for key in keys {
            let v = renames.get(&key).unwrap().clone();
            let mut new_values = BTreeSet::new();

            for key2 in &v {
                if let Some(translations) = renames.get(key2) {
                    for key3 in translations {
                        if *key3 == key {
                            continue;
                        }

                        if !v.contains(key3) {
                            //println!("{key3} is a translation for {key2} but wasnt in the list for {key}");
                            new_values.insert(key3.clone());
                            changes = true;
                        }
                    }
                }
            }

            renames.entry(key).or_default().extend(new_values);
        }
        if !changes {
            break;
        }
    }
    renames
}

impl Solver {
    fn new(connections: &Vec<(String, Conn)>) -> Self {
        println!("{} connections", connections.len());
        let mut grid = BTreeMap::new();
        let mut conns: BTreeMap<String, Vec<Conn>> = BTreeMap::new();
        for (ln, c) in connections {
            match c {
                Conn::Coord(v) => {
                    grid.insert(ln.clone(), *v);
                }
                Conn::Between(_, _) | Conn::Extended(_, _) => {
                    conns.entry(ln.clone()).or_default().push(c.clone());
                }
                Conn::Diff(_v, _a) => {
                    conns.entry(ln.clone()).or_default().push(c.clone());
                    //let v2 = *v * -1;
                    //conns.entry(a.to_string()).or_default().push(Conn::Diff(v2, ln.to_string()));
                }
            }
        }

        Self { grid, conns }
    }

    fn fill_unknowns(&mut self) {
        println!("Fill Grid");

        loop {
            let mut found = 0;
            for (name, conns) in &self.conns {
                if self.grid.contains_key(name) {
                    continue;
                }
                for c in conns {
                    match c {
                        Conn::Coord(_) => panic!(),
                        Conn::Diff(v, a) => match self.grid.get(a) {
                            None => {}
                            Some(v_a) => {
                                self.grid.insert(name.clone(), *v + *v_a);
                                //println!("Found {name} through diff with {a}");
                                found += 1;
                                break;
                            }
                        },
                        Conn::Between(a, b) => {
                            if let (Some(v_a), Some(v_b)) = (self.grid.get(a), self.grid.get(b)) {
                                self.grid.insert(name.clone(), (*v_a + *v_b) / 2);
                                //println!("Found {name} through Between {a} and {b}");
                                found += 1;
                                break;
                            }
                        }
                        Conn::Extended(a, b) => {
                            if let (Some(v_a), Some(v_b)) = (self.grid.get(a), self.grid.get(b)) {
                                self.grid.insert(name.clone(), *v_a * 2 - *v_b);
                                //println!("Found {name} through Extended from {a} to {b}");
                                found += 1;
                                break;
                            }
                        }
                    }
                }
            }
            if found == 0 {
                break;
            }
        }
    }

    fn find_algebraic(&self, start: &str) -> Vec2D {
        let mut paths = VecDeque::new();
        paths.push_back((start, 0));
        let mut equations = Vec::new();
        let mut visited: BTreeSet<String> = BTreeSet::new();
        visited.insert(start.to_string());
        loop {
            if paths.is_empty() {
                break;
            }
            let (name, depth) = paths.pop_front().unwrap();
            if let Some(v) = self.grid.get(name) {
                equations.push((name, Conn::Coord(*v), depth));
                continue;
            }
            let conns = self.conns.get(name).unwrap();
            if conns.len() == 1 && name != "X" {
                println!("{name} is a dead end");
            }
            //println!("{name} has {} connections" , conns.len());
            for c in conns {
                match c {
                    Conn::Diff(_v, s) => {
                        if visited.contains(s) {
                            continue;
                        }
                    }
                    Conn::Extended(a, b) => {
                        if visited.contains(a) && visited.contains(b) {
                            continue;
                        }
                    }
                    Conn::Between(a, b) => {
                        if visited.contains(a) && visited.contains(b) {
                            continue;
                        }
                    }
                    _ => {
                        panic!("Should not happen")
                    }
                };
                equations.push((name, c.clone(), depth));
                //println!("   {name} {}", c.as_eq());
                match c {
                    Conn::Extended(a, b) => {
                        if !visited.contains(a) {
                            visited.insert(a.to_string());
                            paths.push_back((a, depth + 1));
                        }
                        if !visited.contains(b) {
                            visited.insert(b.to_string());
                            paths.push_back((b, depth + 1));
                        }
                    }
                    Conn::Between(a, b) => {
                        if !visited.contains(a) {
                            visited.insert(a.to_string());
                            paths.push_back((a, depth + 1));
                        }
                        if !visited.contains(b) {
                            visited.insert(b.to_string());
                            paths.push_back((b, depth + 1));
                        }
                    }
                    Conn::Diff(_v, s) => {
                        visited.insert(s.to_string());
                        paths.push_back((s, depth + 1));
                    }
                    _ => {}
                }
            }
        }

        // Keep track of the multiplier for each term
        let mut eq: BTreeMap<&str, i64> = BTreeMap::new();

        // Start from the Equation multi * 'start' = multi * 'start' + m
        // multi should be chosen large enough such that at no point in the logic factors would get
        // below 1
        let multi = 2048;
        eq.insert(start, multi);
        let mut m = Vec2D { x: 0, y: 0 };
        for (name, c, depth) in equations.iter() {
            let f = *eq.get(name).unwrap();
            match c {
                Conn::Coord(v) => m = m + *v * f,
                Conn::Diff(v, s) => {
                    m = m + *v * f;
                    *eq.entry(s).or_default() += f;
                }
                Conn::Between(a, b) => {
                    if f == 1 {
                        panic!();
                    } else {
                        *eq.entry(a).or_default() += f / 2;
                        *eq.entry(b).or_default() += f / 2;
                    }
                }
                Conn::Extended(a, b) => {
                    *eq.entry(a).or_default() += f * 2;
                    *eq.entry(b).or_default() -= f;
                }
            }
            eq.remove(name);
            println!("{depth}: {} {}", name, c.as_eq());
            print!("   =");
            print_eq(&eq, m, multi);
        }
        print_eq(&eq, m, multi);
        m / multi
    }

    fn remove_dead_ends(&mut self) {
        loop {
            let mut dead_ends = BTreeSet::new();
            for (name, conns) in &self.conns {
                if self.grid.contains_key(name) {
                    continue;
                }
                if name == "X" {
                    continue;
                }
                if name == "SHOVEL" {
                    continue;
                }
                if conns.len() == 1 {
                    if name == "X" {
                        println!("{name} is a dead end");
                        println!("    {:?}", conns[0]);
                    }
                    dead_ends.insert(name);
                }
            }
            println!("Found {} dead ends", dead_ends.len());
            if dead_ends.is_empty() {
                break;
            }
            let mut new_conns = BTreeMap::new();
            for (name, conns) in &self.conns {
                if dead_ends.contains(&name) {
                    continue;
                }
                let mut new_c = Vec::new();
                for c in conns {
                    match c {
                        Conn::Coord(_) => {
                            todo!()
                        }
                        Conn::Diff(v, s) if dead_ends.contains(&s) => continue,
                        Conn::Between(a, b) if dead_ends.contains(&a) || dead_ends.contains(&b) => {
                            continue;
                        }
                        Conn::Extended(a, b)
                            if dead_ends.contains(&a) || dead_ends.contains(&b) =>
                        {
                            continue;
                        }
                        _ => {}
                    }
                    new_c.push(c.clone());
                }
                new_conns.insert(name.to_string(), new_c);
            }
            self.conns = new_conns;
        }
    }

    #[allow(dead_code)]
    fn get_coord(&mut self, ln: &str) -> Option<Vec2D> {
        // Simpler algorithm.
        // Recursively traverse through the tree, until all branches reach nodes that have defined
        // locations
        // Works for part1 and the example
        if let Some(v) = self.grid.get(ln) {
            return Some(*v);
        }
        for c in self.conns.get(ln).unwrap_or(&Vec::new()) {
            let out = match c.clone() {
                Conn::Coord(_) => {
                    todo!()
                }
                Conn::Diff(v, s) => self.get_coord(&s).unwrap() + v,
                Conn::Between(a, b) => {
                    (self.get_coord(&a).unwrap() + self.get_coord(&b).unwrap()) / 2
                }
                Conn::Extended(a, b) => {
                    self.get_coord(&a).unwrap() * 2 - self.get_coord(&b).unwrap()
                }
            };
            self.grid.insert(ln.to_string(), out);
            //println!("Get {ln}: Got {out:?}");
            return Some(out);
        }
        //println!("No connections found for {ln}");
        None
    }
}

fn get_part1(grid: &mut Solver) -> (i64, i64) {
    let v = grid.find_algebraic("SHOVEL");
    //let v = grid.get_coord("SHOVEL").unwrap();
    (v.x, v.y)
}

fn print_eq(eq: &BTreeMap<&str, i64>, m: Vec2D, multi: i64) {
    // print!("{multi} * {start} = ");
    print!("{multi} * {}", m / multi);
    for (s, f) in eq.iter() {
        if *f == 0 {
            continue;
        } else if *f > 0 {
            print!(" + {f} * {s}");
        } else {
            print!(" - {} * {s}", -f);
        }
    }
    println!();
}

fn get_part2(solver: &mut Solver) -> (i64, i64) {
    // First fill any unknowns that can be directly deduced from known nodes
    // Not actually necessary for the final solve
    // But does mean that less steps are required
    solver.fill_unknowns();

    // Then remove any connections that lead to dead ends.
    // I.e. to undefined nodes that have only one connection
    // This is necessary for the final solve
    solver.remove_dead_ends();
    let v = solver.find_algebraic("X");
    (v.x, v.y)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1() {
        let a = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
F is -5,+5 from X
D is between E and B";
        let connections = a.lines().map(Conn::new).collect::<Vec<(String, Conn)>>();
        println!("{} connection", connections.len());
        let mut solver = Solver::new(&connections);

        assert_eq!(solver.get_coord("A"), Some(Vec2D { x: 10606, y: 13707 }));
        assert_eq!(solver.get_coord("B"), Some(Vec2D { x: 10623, y: 13546 }));
        assert_eq!(solver.get_coord("C"), Some(Vec2D { x: 10410, y: 13777 }));
        assert_eq!(solver.get_coord("E"), Some(Vec2D { x: 10379, y: 13888 }));
        assert_eq!(solver.get_coord("D"), Some(Vec2D { x: 10501, y: 13717 }));
        assert_eq!(solver.get_coord("F"), Some(Vec2D { x: 9960, y: 13817 }));

        assert_eq!(read_contents(&a).0, (10185, 13797));
    }

    #[test]
    fn part2() {
        let a = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
F is -5,+5 from X
D is between E and B";
        assert_eq!(read_contents(&a).1, (9965, 13812));
    }
}

// SHOVEL = 0.5  * (F + C)
// 32 * SHOVEL = 16 * F + 16 * C
// 1. F = 9960, 13817
// 1. C = D + (-91, 60)
//
// => 32 * SHOVEL = 16 * (9960, 13817) + 16 * D + 16 * (-91, 60)
// 2. D = 0.5 * (E + B
//
// => 32 * SHOVEL =
//
//

// MGHTV = NKKKRJ + 182
// MGHTV = 0.5 * (16726 + PJTNTT)
// MGHTV = (2 * WBSVVC - 17020)
//
// WMPGV: (17498, 16726)
// KR: (18229, 17020)
