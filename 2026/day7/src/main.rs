use clap::Parser;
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
    println!("Part 1 answer is {:?}", res.0);
    println!("Part 2 answer is {:?}", res.1);
    let elapsed = start.elapsed();
    println!("Execution lasted {elapsed:.2?}");
}

fn read_contents(cont: &str) -> ((i64, i64), (i64, i64)) {
    let mut connections = cont.lines().map(Conn::new).collect::<Vec<(String, Conn)>>();
    let mut grid = Grid::new(&connections);
    let part1 = get_part1(&mut grid);
    let part2 = get_part2(&mut grid);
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
    fn new(ln: &str) -> (String, Conn) {
        let (a, b) = ln.split_once(" is ").unwrap();
        let name = a.trim();
        let parts = b.split_whitespace().collect::<Vec<_>>();
        let conn = match parts[0] {
            "between" => Conn::Between(parts[1].to_string(), parts[3].to_string()),
            "at" => Conn::Coord(Vec2D::from_string(parts[1])),
            _ => Conn::Diff(Vec2D::from_string(parts[0]), parts[2].to_string()),
        };
        (name.to_string(), conn)
    }
}

#[derive(Debug)]
struct Grid {
    grid: BTreeMap<String, Vec2D>,
    conns: BTreeMap<String, Vec<Conn>>,
    renames: BTreeMap<String, Vec<String>>,
}

impl Grid {
    fn new(connections: &Vec<(String, Conn)>) -> Self {
        let mut all_connections: BTreeMap<Conn, String> = BTreeMap::new();
        println!("{} connections", connections.len());
        let mut renames: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for (name, c) in connections {
            if all_connections.contains_key(c) {
                let name2 = all_connections.get(c).unwrap().to_string();
                //println!("Found duplicate {c:?} for {name} with {name2}");
                renames.entry(name2.to_string()).or_default().push(name.to_string());
                renames.entry(name.to_string()).or_default().push(name2.to_string());
            }
            for (name2, c2) in connections {
                if c == c2 {
                    continue;
                }
                if name2 == name {
                    match (c, c2) {
                        (Conn::Between(a,b), Conn::Between(c,d)) => {
                            if a == c || b == d {
                                dbg!(&c, c2);
                            }
                        },
                        _ => {},
                    }
                }
            }
            all_connections.insert(c.clone(), name.to_string());
        }

        let mut grid = BTreeMap::new();
        let mut conns: BTreeMap<String, Vec<Conn>> = BTreeMap::new();
        for (ln, c) in connections {
            match c {
                Conn::Coord(v) => {
                    grid.insert(ln.to_string(), *v);
                }
                Conn::Between(_, _) => {
                    conns.entry(ln.to_string()).or_default().push(c.clone());
                }
                Conn::Diff(v, a) => {
                    conns.entry(ln.to_string()).or_default().push(c.clone());
                    //let v2 = *v * -1;
                    //conns.entry(a.to_string()).or_default().push(Conn::Diff(v2, ln.to_string()));
                }
                Conn::Extended(v, a) => {
                    panic!("There shouldn't be any extended connections at this point")
                }
            }
        }
        for (ln, c) in connections {
            match c {
                Conn::Diff(v, a) => {
                    if grid.contains_key(a) {
                        continue;
                    }
                    //if conns.contains_key(a) {
                    //continue;
                    //}
                    let v2 = *v * -1;
                    conns
                        .entry(a.to_string())
                        .or_default()
                        .push(Conn::Diff(v2, ln.to_string()));
                }
                Conn::Between(a, b) => {
                    if !grid.contains_key(a) {
                        conns
                            .entry(a.to_string())
                            .or_default()
                            .push(Conn::Extended(ln.to_string(), b.to_string()));
                    }
                    if !grid.contains_key(b) {
                        conns
                            .entry(b.to_string())
                            .or_default()
                            .push(Conn::Extended(ln.to_string(), a.to_string()));
                    }
                }
                _ => continue,
            }
        }
        Self { grid, conns, renames }
    }

    fn fill_grid(&mut self) {
        println!("Fill Grid");
        let mut j = 0;
        let mut final_round = false;

        loop {
            let mut found = 0;
            j += 1;
            dbg!(&j);
            let mut missing = 0;
            for (name, conns) in self.conns.iter() {
                if self.grid.contains_key(name) {
                    continue;
                }
                let db = final_round
                    && (name == "DPKR"
                        || name == "X"
                        || name == "QM"
                        || name == "CP"
                        || name == "MFPM"
                        || name == "BHD");
                missing += 1;
                if db {
                    println!();
                    println!();
                    println!("Missing {name}");
                }
                for c in conns {
                    if db {
                        dbg!(&c);
                    }
                    match c {
                        Conn::Coord(_) => panic!(),
                        Conn::Diff(v, a) => match self.grid.get(a) {
                            None => continue,
                            Some(v_a) => {
                                self.grid.insert(name.to_string(), *v + *v_a);
                                println!("Found {name} through diff with {a}");
                                found += 1;
                                break;
                            }
                        },
                        Conn::Between(a, b) => match (self.grid.get(a), self.grid.get(b)) {
                            (Some(v_a), Some(v_b)) => {
                                self.grid.insert(name.to_string(), *v_a + *v_b);
                                println!("Found {name} through Between {a} and {b}");
                                found += 1;
                                break;
                            }
                            x => {
                                continue;
                                if final_round && (x.0.is_some() || x.1.is_some()) {
                                    dbg!(&x);
                                }
                            }
                        },
                        Conn::Extended(a, b) => match (self.grid.get(a), self.grid.get(b)) {
                            (Some(v_a), Some(v_b)) => {
                                self.grid.insert(name.to_string(), *v_a * 2 - *v_b);
                                println!("Found {name} through Extended from {a} to {b}");
                                found += 1;
                                break;
                            }
                            x => {
                                continue;
                                if final_round && (x.0.is_some() || x.1.is_some()) {
                                    dbg!(&x);
                                }
                            }
                        },
                    }
                }
            }
            println!("{missing} were missing, found {found}");
            if found == 0 {
                if final_round {
                    break;
                }
                final_round = true;
            }
        }
    }

    fn get_coord(&mut self, ln: &str) -> Vec2D {
        //println!("Get {ln}");
        match self.grid.get(ln) {
            Some(v) => {
                return *v;
            }
            _ => {}
        }
        for c in self.conns.get(ln).unwrap_or(&Vec::new()) {
            let out = match c.clone() {
                Conn::Coord(v) => {
                    todo!()
                }
                Conn::Diff(v, s) => self.get_coord(&s) + v,
                Conn::Between(a, b) => (self.get_coord(&a) + self.get_coord(&b)) / 2,
                Conn::Extended(a, b) => self.get_coord(&a) * 2 - self.get_coord(&b),
            };
            self.grid.insert(ln.to_string(), out);
            //println!("Get {ln}: Got {out:?}");
            return out;
        }
        //println!("No connections found for {ln}");
        Vec2D { x: 0, y: 0 }
    }
}

fn get_part1(grid: &mut Grid) -> (i64, i64) {
    let v = grid.get_coord("SHOVEL");
    (v.x, v.y)
}

fn search_path(grid: &Grid) {
    let mut path = Vec::new();
    path.push(("X".to_string(), vec![]));
    let mut seen = BTreeSet::new();
    seen.insert("X".to_string());

    loop {
        if path.is_empty() {
            break;
        }
        let (p,v) = path.pop().unwrap();
        if grid.grid.contains_key(&p) {
            continue;
        }
        let mut new_v = v.clone();
        new_v.push(p.clone());
        seen.insert(p.clone());
        let mut found = false;
        for c in grid.conns.get(&p).unwrap_or(&Vec::new()) {
            match c {
                Conn::Diff(v,s) =>  {
                    println!("{p} is {v:?} from {s}");
                    match grid.grid.get(s) {
                        Some(v) => {println!("    {s} is at {v}");},
                        None => {},
                    }
                    if !new_v.contains(s) && !seen.contains(s) {
                        path.push((s.clone(), new_v.clone()));
                        found = true;
                    }
                }
                Conn::Between(a,b) => {
                    println!("{p} is between {a} and {b}");
                    if !new_v.contains(a) && !seen.contains(a) {
                        path.push((a.clone(), new_v.clone()));
                        found = true;
                    }

                    if !new_v.contains(b) && !seen.contains(b) {
                        path.push((b.clone(), new_v.clone()));
                        found = true;
                    }
                    match grid.grid.get(a) {
                        Some(v) => {println!("    {a} is at {v}");},
                        None => {},
                    }
                    match grid.grid.get(b) {
                        Some(v) => {println!("    {b} is at {v}");},
                        None => {},
                    }
                }

                Conn::Extended(a,b) => {
                    println!("{p} extends from {a} to {b} ({a} is between {p} and {b})");
                    if !new_v.contains(a) && !seen.contains(a) {
                        path.push((a.clone(), new_v.clone()));
                        found = true;
                    }
                    if !new_v.contains(b) && !seen.contains(b) {
                        path.push((b.clone(), new_v.clone()));
                        found = true;
                    }
                    match grid.grid.get(a) {
                        Some(v) => {println!("    {a} is at {v}");},
                        None => {},
                    }
                    match grid.grid.get(b) {
                        Some(v) => {println!("    {b} is at {v}");},
                        None => {},
                    }
                }
                _ => continue 
            }
        }
        if !found {
            println!("Path ended:\n{new_v:?}");
            break;
        }
    }
}

fn get_part2(grid: &mut Grid) -> (i64, i64) {
    grid.fill_grid();

    match grid.grid.get("X") {
        Some(v) => (v.x, v.y),
        None => (0,0),
    }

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
D is between E and B";
        let connections = a.lines().map(Conn::new).collect::<Vec<(String, Conn)>>();
        println!("{} connection", connections.len());
        let mut grid = Grid::new(&connections);

        assert_eq!(grid.get_coord("A"), Vec2D { x: 10606, y: 13707 });
        assert_eq!(grid.get_coord("B"), Vec2D { x: 10623, y: 13546 });
        assert_eq!(grid.get_coord("C"), Vec2D { x: 10410, y: 13777 });
        assert_eq!(grid.get_coord("E"), Vec2D { x: 10379, y: 13888 });
        assert_eq!(grid.get_coord("D"), Vec2D { x: 10501, y: 13717 });
        assert_eq!(grid.get_coord("F"), Vec2D { x: 9960, y: 13817 });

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
F is -5,+5 FROM X
D is between E and B";
        assert_eq!(read_contents(&a).1, (9965, 13812));
    }
}
