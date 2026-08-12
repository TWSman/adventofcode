use clap::Parser;
use shared::Dir3D;
use shared::Vec3D;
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

#[derive(Debug, Clone)]
struct Scanner {
    beacons: BTreeSet<Vec3D>,
}

impl Scanner {
    fn new() -> Self {
        Self {
            beacons: BTreeSet::new(),
        }
    }

    fn add_beacon(&mut self, beacon: Vec3D) {
        self.beacons.insert(beacon);
    }

    fn len(&self) -> usize {
        self.beacons.len()
    }

    fn get_rotated(&self, rotation: &[isize]) -> Self {
        let mut new = self.clone();
        new.beacons = self
            .beacons
            .iter()
            .map(|v| apply_to_vec(*v, rotation))
            .collect::<BTreeSet<_>>();
        new
    }

    fn combine(
        &self,
        other: &Scanner,
        permutations: &BTreeSet<Vec<isize>>,
    ) -> Option<(Self, Vec3D)> {
        // Try to find overlap with the other
        // Looping over all pairs of elements is very slow
        for perm in permutations {
            // Check all rotations
            let rotated = other.get_rotated(perm);
            for elem1 in &self.beacons {
                for elem2 in &rotated.beacons {
                    let diff = *elem1 - *elem2;
                    let tmp = rotated
                        .beacons
                        .iter()
                        .map(|elem| *elem + diff)
                        .collect::<BTreeSet<_>>();
                    let overlap = self.beacons.intersection(&tmp).count();
                    if overlap >= 12 {
                        let mut new = self.clone();
                        new.beacons = self.beacons.union(&tmp).copied().collect::<BTreeSet<_>>();
                        return Some((new, diff));
                    }
                }
            }
        }
        None
    }
}

fn get_permutations() -> BTreeSet<Vec<isize>> {
    let mut set = BTreeSet::new();
    let rotations = [
        None,
        Some(Dir3D::N),
        Some(Dir3D::S),
        Some(Dir3D::E),
        Some(Dir3D::W),
        Some(Dir3D::U),
        Some(Dir3D::D),
    ];
    for rotation1 in rotations {
        let perm1 = get_permutation(rotation1);
        for rotation2 in rotations {
            let perm2 = get_permutation(rotation2);
            let tmp = apply_permutation(&perm1, &perm2);
            for rotation3 in rotations {
                let perm3 = get_permutation(rotation3);
                set.insert(apply_permutation(&tmp, &perm3));
            }
        }
    }
    set
}

fn apply_to_vec(start: Vec3D, perm: &[isize]) -> Vec3D {
    let a = perm[0].unsigned_abs();
    let b = perm[1].unsigned_abs();
    let c = perm[2].unsigned_abs();

    let x_sign = if perm[0] > 0 { 1 } else { -1 };
    let y_sign = if perm[1] > 0 { 1 } else { -1 };
    let z_sign = if perm[2] > 0 { 1 } else { -1 };

    let x = x_sign
        * match a {
            1 => start.x,
            2 => start.y,
            3 => start.z,
            _ => panic!(),
        };

    let y = y_sign
        * match b {
            1 => start.x,
            2 => start.y,
            3 => start.z,
            _ => panic!(),
        };

    let z = z_sign
        * match c {
            1 => start.x,
            2 => start.y,
            3 => start.z,
            _ => panic!(),
        };
    Vec3D { x, y, z }
}

fn apply_permutation(start: &[isize], perm: &[isize]) -> Vec<isize> {
    let a = perm[0].unsigned_abs() - 1;
    let b = perm[1].unsigned_abs() - 1;
    let c = perm[2].unsigned_abs() - 1;

    let a_sign = if perm[0] > 0 { 1 } else { -1 };
    let b_sign = if perm[1] > 0 { 1 } else { -1 };
    let c_sign = if perm[2] > 0 { 1 } else { -1 };
    vec![a_sign * start[a], b_sign * start[b], c_sign * start[c]]
}

fn get_permutation(dir: Option<Dir3D>) -> Vec<isize> {
    match dir {
        None => vec![1, 2, 3],            // Identity
        Some(Dir3D::N) => vec![3, 2, -1], // Positive y rotation
        Some(Dir3D::S) => vec![-3, 2, 1], // Negative y rotation

        Some(Dir3D::E) => vec![1, -3, 2], // Positive x rotation
        Some(Dir3D::W) => vec![1, 3, -2], // Negative x rotation
        Some(Dir3D::U) => vec![-2, 1, 3], // Positive z rotation
        Some(Dir3D::D) => vec![2, -1, 3], // Negative z rotation
    }
}

fn read_contents(cont: &str) -> (i64, i64) {
    let mut scanners = Vec::new();
    let mut i = 0;
    for line in cont.lines() {
        if line.contains("scanner") {
            scanners.push(Scanner::new());
            i = scanners.len() - 1;
            continue;
        }
        if !line.is_empty() {
            let vec = Vec3D::from_string(line);
            scanners[i].add_beacon(vec);
        }
    }
    let (part1, diffs) = get_part1(&scanners);
    let part2 = get_part2(&diffs);
    (part1, part2)
}

fn get_part1(scanners: &[Scanner]) -> (i64, Vec<Vec3D>) {
    let permutations = get_permutations();
    let mut total = scanners.first().unwrap().clone();
    let mut taken = scanners.iter().map(|_| false).collect::<Vec<_>>();
    taken[0] = true;
    let mut diffs = scanners
        .iter()
        .map(|_| Vec3D { x: 0, y: 0, z: 0 })
        .collect::<Vec<_>>();

    while !taken.iter().all(|v| *v) {
        for (i, scanner) in scanners.iter().enumerate() {
            if taken[i] {
                continue;
            }

            if let Some((tmp, diff)) = total.combine(scanner, &permutations) {
                println!("Found match for scanner {i}");
                total = tmp;
                taken[i] = true;
                diffs[i] = diff;
            }
        }
    }
    (total.len() as i64, diffs)
}

fn get_part2(diffs: &[Vec3D]) -> i64 {
    let mut max_manhattan = 0;
    for a in diffs {
        for b in diffs {
            let manhattan = a.manhattan(b);
            if manhattan > max_manhattan {
                max_manhattan = manhattan
            }
        }
    }
    max_manhattan
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn permutations() {
        let a = vec![1, 2, 3];
        let b = vec![1, 2, 3];
        assert_eq!(apply_permutation(&a, &b), vec![1, 2, 3]);

        let b = vec![3, 2, 1];
        assert_eq!(apply_permutation(&a, &b), vec![3, 2, 1]);

        let set = get_permutations();
        assert_eq!(set.len(), 24);
    }

    #[test]
    fn part1() {
        let a = "--- scanner 0 ---
404,-588,-901
528,-643,409
-838,591,734
390,-675,-793
-537,-823,-458
-485,-357,347
-345,-311,381
-661,-816,-575
-876,649,763
-618,-824,-621
553,345,-567
474,580,667
-447,-329,318
-584,868,-557
544,-627,-890
564,392,-477
455,729,728
-892,524,684
-689,845,-530
423,-701,434
7,-33,-71
630,319,-379
443,580,662
-789,900,-551
459,-707,401

--- scanner 1 ---
686,422,578
605,423,415
515,917,-361
-336,658,858
95,138,22
-476,619,847
-340,-569,-846
567,-361,727
-460,603,-452
669,-402,600
729,430,532
-500,-761,534
-322,571,750
-466,-666,-811
-429,-592,574
-355,545,-477
703,-491,-529
-328,-685,520
413,935,-424
-391,539,-444
586,-435,557
-364,-763,-893
807,-499,-711
755,-354,-619
553,889,-390

--- scanner 2 ---
649,640,665
682,-795,504
-784,533,-524
-644,584,-595
-588,-843,648
-30,6,44
-674,560,763
500,723,-460
609,671,-379
-555,-800,653
-675,-892,-343
697,-426,-610
578,704,681
493,664,-388
-671,-858,530
-667,343,800
571,-461,-707
-138,-166,112
-889,563,-600
646,-828,498
640,759,510
-630,509,768
-681,-892,-333
673,-379,-804
-742,-814,-386
577,-820,562

--- scanner 3 ---
-589,542,597
605,-692,669
-500,565,-823
-660,373,557
-458,-679,-417
-488,449,543
-626,468,-788
338,-750,-386
528,-832,-391
562,-778,733
-938,-730,414
543,643,-506
-524,371,-870
407,773,750
-104,29,83
378,-903,-323
-778,-728,485
426,699,580
-438,-605,-362
-469,-447,-387
509,732,623
647,635,-688
-868,-804,481
614,-800,639
595,780,-596

--- scanner 4 ---
727,592,562
-293,-554,779
441,611,-461
-714,465,-776
-743,427,-804
-660,-479,-426
832,-632,460
927,-485,-438
408,393,-506
466,436,-512
110,16,151
-258,-428,682
-393,719,612
-211,-452,876
808,-476,-593
-575,615,604
-485,667,467
-680,325,-822
-627,-443,-432
872,-547,-609
833,512,582
807,604,487
839,-516,451
891,-625,532
-652,-548,-490
30,-46,-14";
        assert_eq!(read_contents(&a), (79,3621));
    }
}
