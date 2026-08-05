use clap::Parser;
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

#[derive(Debug, Clone, Copy, Ord, PartialOrd, PartialEq, Eq)]
enum NodeKind {
    Small,
    Large,
}

#[derive(Debug, Clone)]
struct Node {
    connections: BTreeSet<(String, NodeKind)>,
}

impl Node {
    fn new() -> Self {
        Self {
            connections: BTreeSet::new(),
        }
    }

    fn add_connection(&mut self, other: String) {
        let nodekind = if other.chars().next().unwrap().is_ascii_uppercase() {
            NodeKind::Large
        } else {
            NodeKind::Small
        };
        self.connections.insert((other, nodekind));
    }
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

fn read_nodes(cont: &str) -> BTreeMap<String, Node> {
    let mut nodes: BTreeMap<String, Node> = BTreeMap::new();

    for line in cont.lines() {
        let (start, end) = line.split_once('-').unwrap();
        nodes.entry(start.to_string()).or_insert(Node::new());
        nodes.entry(end.to_string()).or_insert(Node::new());

        if start != "end" && end != "start" {
            nodes
                .get_mut(start)
                .unwrap()
                .add_connection(end.to_string());
        }

        if end != "end" && start != "start" {
            nodes
                .get_mut(end)
                .unwrap()
                .add_connection(start.to_string());
        }
    }
    nodes
}

fn read_contents(cont: &str) -> (i64, i64) {
    let nodes = read_nodes(cont);

    println!("{} Nodes", nodes.len());
    let part1 = get_routes(&nodes, false);
    let part2 = get_routes(&nodes, true);
    (part1, part2)
}

fn get_routes(nodes: &BTreeMap<String, Node>, part2: bool) -> i64 {
    let mut heads: Vec<(&str, usize, Vec<String>, bool)> = Vec::new();
    let end = "end";
    heads.push(("start", 0, vec!["start".to_string()], false));
    let mut routes = 0;
    loop {
        if heads.is_empty() {
            break;
        }
        let (head, n, history, repeated_visit) = heads.pop().unwrap();
        if !nodes.contains_key(head) {
            continue;
        }
        let node = nodes.get(head).unwrap();
        for (target, kind) in node.connections.iter() {
            let mut repeated_visit = repeated_visit;
            if *kind == NodeKind::Small && history.contains(target) {
                // In part2 we can do a single repeated visit
                if !repeated_visit && part2 {
                    repeated_visit = true;
                } else {
                    continue;
                }
            }
            if target == end {
                routes += 1;
            } else {
                let mut new_history = history.clone();
                new_history.push(target.to_string());
                heads.push((target, n + 1, new_history, repeated_visit));
            }
        }
    }
    routes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn example() {
        let a = "start-A
start-b
A-c
A-b
b-d
A-end
b-end";
        let nodes = read_nodes(&a);
        assert_eq!(nodes.len(), 6);
        assert_eq!(get_routes(&nodes, false), 10);
        assert_eq!(get_routes(&nodes, true), 36);

        let b = "dc-end
HN-start
start-kj
dc-start
dc-HN
LN-dc
HN-end
kj-sa
kj-HN
kj-dc";

        let nodes = read_nodes(&b);
        assert_eq!(get_routes(&nodes, false), 19);
        assert_eq!(get_routes(&nodes, true), 103);

        let c = "fs-end
he-DX
fs-he
start-DX
pj-DX
end-zg
zg-sl
zg-pj
pj-he
RW-he
fs-DX
pj-RW
zg-RW
start-pj
he-WI
zg-he
pj-fs
start-RW";
        let nodes = read_nodes(&c);
        assert_eq!(get_routes(&nodes, false), 226);
        assert_eq!(get_routes(&nodes, true), 3509);
    }
}
