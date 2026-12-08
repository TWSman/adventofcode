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
    println!("Originally: {} connections", connections.len());
    let mut inverted = Vec::new();
    for (n, c) in &connections {
        if let Conn::Diff(v,a) = c {
            let v2 = *v * -1;
            inverted.push((a.clone(), Conn::Diff(v2, n.clone())));
        }
    }
    println!("{} inverted connections", inverted.len());
    connections.extend(inverted);

    let new_connections = filter_connections(&connections);
    println!("After filtering: {} connections", new_connections.len());

    let new_connections = filter_connections(&new_connections);
    println!(
        "After second filtering: {} connections",
        new_connections.len()
    );

    let mut new_connections = filter_connections(&new_connections);
    println!(
        "After third filtering: {} connections",
        new_connections.len()
    );

    let mut extended = Vec::new();
    if true {
        for (ln, c) in &new_connections {
            if let Conn::Between(a, b) = c {
                extended.push((a.clone(), Conn::Extended(ln.clone(), b.clone())));
                extended.push((b.clone(), Conn::Extended(ln.clone(), a.clone())));
            }
        }
        println!("{} extended connections", &extended.len());
        new_connections.extend(extended);
    }


    //new_connections.retain(|(name, c)| c.is_ordered(name));
    //println!("After filtering filtering: {} connections", new_connections.len());

    let mut solver = Solver::new(&new_connections);
    //let part1 = (0,0);
    //let part2 = (0,0);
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

fn filter_connections(connections: &Vec<(String, Conn)>) -> Vec<(String, Conn)> {
    let mut new_connections: Vec<(String, Conn)> = Vec::new();
    let renames = find_renames(connections);
    let mut rename_map = BTreeMap::new();
    for (name, alts) in &renames {
        let last = alts.iter().last().unwrap();
        if last > name {
            rename_map.insert(name, last.clone());
        }
    }
    dbg!(&rename_map);
    for (name, connection) in connections {
        let new_name = rename_map.get(name).map_or_else(|| name.clone(), std::clone::Clone::clone);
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
                todo!()
            }
            _ => connection.clone(),
        };
        let mut found = false;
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
                            renames
                                .entry(b.clone())
                                .or_default()
                                .insert(d.clone());
                            renames
                                .entry(d.clone())
                                .or_default()
                                .insert(b.clone());
                        }
                        if a == d {
                            //println!("{b} and {c} are the same");
                            //dbg!(&name1, c1, name2, c2);
                            renames
                                .entry(b.clone())
                                .or_default()
                                .insert(c.clone());
                            renames
                                .entry(c.clone())
                                .or_default()
                                .insert(b.clone());
                        }
                        if b == c {
                            //println!("{a} and {d} are the same");
                            renames
                                .entry(a.clone())
                                .or_default()
                                .insert(d.clone());
                            renames
                                .entry(d.clone())
                                .or_default()
                                .insert(a.clone());
                            //dbg!(&name1, c1, name2, c2);
                        }
                        if b == d {
                            //println!("{a} and {c} are the same");
                            renames
                                .entry(a.clone())
                                .or_default()
                                .insert(c.clone());
                            renames
                                .entry(c.clone())
                                .or_default()
                                .insert(a.clone());
                            //dbg!(&name1, c1, name2, c2);
                        }
                        //println!();
                    }
                    (Conn::Diff(v_a, a), Conn::Diff(v_b, b)) => {
                        if v_a == v_b {
                            //println!("{a} and {b} are the same");
                            //dbg!(&name1, a, v_a, name2, b, v_b);
                            renames
                                .entry(a.clone())
                                .or_default()
                                .insert(b.clone());
                            renames
                                .entry(b.clone())
                                .or_default()
                                .insert(a.clone());
                        }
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
                Conn::Between(_, _) | Conn::Extended(_,_) => {
                    conns.entry(ln.clone()).or_default().push(c.clone());
                }
                Conn::Diff(_v, _a) => {
                    conns.entry(ln.clone()).or_default().push(c.clone());
                    //let v2 = *v * -1;
                    //conns.entry(a.to_string()).or_default().push(Conn::Diff(v2, ln.to_string()));
                }
            }
        }

        Self {
            grid,
            conns,
        }
    }

    fn print_connections(&self) {
        for (name, conns) in self.conns.iter() {
            for c in conns {
                match c {
                    Conn::Diff(v,s) => {
                        match self.grid.get(s) {
                            Some(v) => {println!("{name} -> {s} ({v:?})");}
                            None => {println!("{name} -> {s}");}
                        }
                    }
                    Conn::Coord(_) => {},
                    Conn::Between(a,b) => {
                        match self.grid.get(a) {
                            Some(v) => {println!("{name} -> {a} ({v:?})");}
                            None => {println!("{name} -> {a}");}
                        }
                        match self.grid.get(b) {
                            Some(v) => {println!("{name} -> {b} ({v:?})");}
                            None => {println!("{name} -> {b}");}
                        }
                    },
                    Conn::Extended(a,b) => {
                        match self.grid.get(a) {
                            Some(v) => {println!("{name} -> {a} ({v:?})");}
                            None => {println!("{name} -> {a}");}
                        }
                        match self.grid.get(b) {
                            Some(v) => {println!("{name} -> {b} ({v:?})");}
                            None => {println!("{name} -> {b}");}
                        }
                    }
                }
            }
        }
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
            for (name, conns) in &self.conns {
                if self.grid.contains_key(name) {
                    continue;
                }
                let db = false && final_round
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
                            None => {},
                            Some(v_a) => {
                                self.grid.insert(name.clone(), *v + *v_a);
                                println!("Found {name} through diff with {a}");
                                found += 1;
                                break;
                            }
                        },
                        Conn::Between(a, b) => match (self.grid.get(a), self.grid.get(b)) {
                            (Some(v_a), Some(v_b)) => {
                                self.grid.insert(name.clone(), *v_a + *v_b);
                                println!("Found {name} through Between {a} and {b}");
                                found += 1;
                                break;
                            }
                            x => {
                                if final_round && (x.0.is_some() || x.1.is_some()) {
                                    //dbg!(&x);
                                }
                            }
                        },
                        Conn::Extended(a, b) => match (self.grid.get(a), self.grid.get(b)) {
                            (Some(v_a), Some(v_b)) => {
                                self.grid.insert(name.clone(), *v_a * 2 - *v_b);
                                println!("Found {name} through Extended from {a} to {b}");
                                found += 1;
                                break;
                            }
                            x => {
                                if final_round && (x.0.is_some() || x.1.is_some()) {
                                    //dbg!(&x);
                                }
                            }
                        },
                    }
                }
            }
            println!(
                "{missing} were missing, found {found}, grid has {} points",
                self.grid.len()
            );

            if found == 0 {
                if final_round {
                    break;
                }
                final_round = true;
            }
        }
    }

    fn get_coord(&mut self, ln: &str, path: Vec<String>) -> Option<Vec2D> {
        if ln == "DPKR" { // This seems to be a dead end
            return None;
        }
        if let Some(v) = self.grid.get(ln) {
            //println!("Already in grid");
            return Some(*v);
        }
        if path.contains(&ln.to_string()) {
            if path.len() > 90 && path[..75].contains(&ln.to_string()) {
                let prev_step = path.last().unwrap();
                dbg!(&prev_step);
                dbg!(&self.conns.get(prev_step));

                println!("Loop detected with {ln}");
                dbg!(&path);
                panic!();
            }
            return None;
        }
        //println!("Get {ln}");
        //dbg!(&path);
        let mut new_path = path.clone();
        new_path.push(ln.to_string());

        if let Some(conns) = self.conns.get(ln) {
            for c in conns.clone() {
                let out = match c {
                    Conn::Coord(_) => {
                        todo!()
                    }
                    Conn::Diff(v, s) => {
                        let cand = self.get_coord(&s, new_path.clone());
                        if let Some(vv) = cand {
                            vv + v
                        } else {
                            continue;
                        }
                    }
                    Conn::Between(a, b) => {

                        let cand_a = self.get_coord(&a, new_path.clone());
                        let cand_b = self.get_coord(&b, new_path.clone());
                        if let Some(vv) = cand_a {
                            if let Some(vv2) = cand_b {
                                (vv + vv2) / 2
                            } else {
                                continue;
                            }
                        } else {
                            continue;
                        }
                    }
                    Conn::Extended(a, b) => {
                        let cand_a = self.get_coord(&a, new_path.clone());
                        let cand_b = self.get_coord(&b, new_path.clone());

                        if let Some(vv_a) = cand_a {
                            if let Some(vv_b) = cand_b {
                                vv_a * 2 - vv_b
                            } else {
                                continue;
                            }
                        } else {
                            continue;
                        }
                    }
                };
                self.grid.insert(ln.to_string(), out);
                println!("Get {ln}: Got {out:?}");
                return Some(out);
            }
        }

        //println!("No connections found for {ln}");
        None
    }
}

fn get_part1(grid: &mut Solver) -> (i64, i64) {
    let v = grid.get_coord("SHOVEL", Vec::new()).unwrap();
    (v.x, v.y)
}

fn search_path(grid: &Solver) {
    let mut path = Vec::new();
    path.push(("X".to_string(), vec![]));
    let mut seen = BTreeSet::new();
    seen.insert("X".to_string());

    loop {
        if path.is_empty() {
            println!("Empty");
            break;
        }
        let (p, v) = path.pop().unwrap();
        if let Some(v) = grid.grid.get(&p) {
            println!("{p} is at {v:?}");
            continue;
        }
        let mut new_v = v.clone();
        new_v.push(p.clone());
        seen.insert(p.clone());
        let mut found = false;
        for c in grid.conns.get(&p).unwrap_or(&Vec::new()) {
            match c {
                Conn::Diff(v, s) => {
                    println!("{p} is {v:?} from {s}");
                    if let Some(v) = grid.grid.get(s) {
                        println!("    {s} is at {v}");
                    }
                    if !seen.contains(s) {
                        path.push((s.clone(), new_v.clone()));
                        found = true;
                    }
                }
                Conn::Between(a, b) => {
                    println!("{p} is between {a} and {b}");
                    if !seen.contains(a) {
                        path.push((a.clone(), new_v.clone()));
                        found = true;
                    }

                    if !seen.contains(b) {
                        path.push((b.clone(), new_v.clone()));
                        found = true;
                    }
                    if let Some(v) = grid.grid.get(a) {
                        println!("    {a} is at {v}");
                    }
                    if let Some(v) = grid.grid.get(b) {
                        println!("    {b} is at {v}");
                    }
                }

                Conn::Extended(a, b) => {
                    println!("{p} extends from {a} to {b} ({a} is between {p} and {b})");
                    if !seen.contains(a) {
                        path.push((a.clone(), new_v.clone()));
                        found = true;
                    }
                    if !seen.contains(b) {
                        path.push((b.clone(), new_v.clone()));
                        found = true;
                    }
                    if let Some(v) = grid.grid.get(a) {
                        println!("    {a} is at {v}");
                    }
                    if let Some(v) = grid.grid.get(b) {
                        println!("    {b} is at {v}");
                    }
                }
                Conn::Coord(_) => {},
            }
        }
        if !found {
            println!("Path ended:\n{new_v:?}");
            //break;
        }
    }
    dbg!(&seen);
    dbg!(seen.len());
}

fn get_part2(grid: &mut Solver) -> (i64, i64) {
    grid.fill_grid();
    grid.print_connections();
    search_path(grid);

    panic!();
    //return (0,0);
    dbg!(&grid.conns.get("X")); // Between SC and FHSPD
    dbg!(&grid.conns.get("DPKR")); // Dead end because of QM
    dbg!(&grid.conns.get("QM"));

    dbg!(&grid.conns.get("SC")); // V from QH
    dbg!(&grid.conns.get("QH")); // Between MQPNGP and JRTWNF
    dbg!(&grid.conns.get("MQPNGP")); // Between TTH and JSGFS
    dbg!(&grid.conns.get("JRTWNF")); // Extends from QH to MQPNGP, or from MF to NMW, or from RMKJW
    // to WDFSDV

    // dbg!(&grid.conns.get("FHSPD"));

    //dbg!(&grid.conns.get("QM"));
    //dbg!(&grid.conns.get("CP"));

    grid.get_coord("X", Vec::new()).map_or((0,0), |v| (v.x, v.y))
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
        let mut grid = Solver::new(&connections);

        assert_eq!(grid.get_coord("A", Vec::new()), Some(Vec2D { x: 10606, y: 13707 }));
        assert_eq!(grid.get_coord("B", Vec::new()), Some(Vec2D { x: 10623, y: 13546 }));
        assert_eq!(grid.get_coord("C", Vec::new()), Some(Vec2D { x: 10410, y: 13777 }));
        assert_eq!(grid.get_coord("E", Vec::new()), Some(Vec2D { x: 10379, y: 13888 }));
        assert_eq!(grid.get_coord("D", Vec::new()), Some(Vec2D { x: 10501, y: 13717 }));
        assert_eq!(grid.get_coord("F", Vec::new()), Some(Vec2D { x: 9960, y: 13817 }));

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
