use clap::Parser;
use shared::Vec3D;
use std::collections::BTreeSet;
use std::fmt;
use std::fmt::Display;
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

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
enum Action {
    On,
    Off,
}

impl Action {
    fn new(ln: &str) -> Self {
        match ln {
            "on" => Self::On,
            "off" => Self::Off,
            _ => panic!(),
        }
    }
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
struct Step {
    action: Action,
    corner1: Vec3D,
    corner2: Vec3D,
}

impl Step {
    fn new(ln: &str) -> Self {
        let (action, coords) = ln.split_once(" ").unwrap();
        let coords = coords.split(",").collect::<Vec<_>>();
        let x = coords[0].split_once('=').unwrap().1;
        let y = coords[1].split_once('=').unwrap().1;
        let z = coords[2].split_once('=').unwrap().1;

        let (x0, x1) = x.split_once("..").unwrap();
        let (y0, y1) = y.split_once("..").unwrap();
        let (z0, z1) = z.split_once("..").unwrap();
        Self {
            action: Action::new(action),
            corner1: Vec3D {
                x: x0.parse::<i64>().unwrap(),
                y: y0.parse::<i64>().unwrap(),
                z: z0.parse::<i64>().unwrap(),
            },
            corner2: Vec3D {
                x: x1.parse::<i64>().unwrap(),
                y: y1.parse::<i64>().unwrap(),
                z: z1.parse::<i64>().unwrap(),
            },
        }
    }

    fn check_overlap(&self, other: &Self) -> bool {
        !(self.corner1.x > other.corner2.x
            || self.corner2.x < other.corner1.x
            || self.corner1.y > other.corner2.y
            || self.corner2.y < other.corner1.y
            || self.corner1.z > other.corner2.z
            || self.corner2.z < other.corner1.z)
    }

    fn fully_inside(&self, other: &Self) -> bool {
        // Check if "self" is fully inside "other"
        self.corner1.x >= other.corner1.x
            && self.corner2.x <= other.corner2.x
            && self.corner1.y >= other.corner1.y
            && self.corner2.y <= other.corner2.y
            && self.corner1.z >= other.corner1.z
            && self.corner2.z <= other.corner2.z
    }

    fn intersection(&self, other: &Self) -> Self {
        // Keeps the action of "self"
        let corner1 = Vec3D {
            x: self.corner1.x.max(other.corner1.x),
            y: self.corner1.y.max(other.corner1.y),
            z: self.corner1.z.max(other.corner1.z),
        };
        let corner2 = Vec3D {
            x: self.corner2.x.min(other.corner2.x),
            y: self.corner2.y.min(other.corner2.y),
            z: self.corner2.z.min(other.corner2.z),
        };
        Self {
            corner1,
            corner2,
            action: self.action,
        }
    }

    fn volume(&self) -> i64 {
        (self.corner2.x - self.corner1.x + 1).abs()
            * (self.corner2.y - self.corner1.y + 1).abs()
            * (self.corner2.z - self.corner1.z + 1).abs()
    }

    fn split_regions(&self, other: &Self) -> Vec<Step> {
        // "self" should be the region that is applied after "other"
        // So if "other" is fully inside "self", the state of "other" no longer matters
        if other.fully_inside(self) {
            return vec![*self];
        }

        if self.check_overlap(other) {
            // If the 2 regions overlap, Their union can be split into 7 cuboid regions.
            // One of them is the intersection. Others are part of only 2 the input regions
            let mut out = Vec::new();
            // First get the intersection. Intersection copies the action from "self".
            let intersection = self.intersection(other);
            out.push(intersection);

            // The splitting is done such that if some segment could be part of several cuboids,
            // The first 2 cuboids (pos_x / neg_x) take precedence over the remaining 4
            // And the next 2 cuboids (pos_y / neg_y) take precedence over the remaining 2 (pos_z /
            // neg_z)
            //
            //
            // 1: Get the region right (+x) of intersection region
            let which = if self.corner2.x > other.corner2.x {
                self
            } else {
                other
            };
            let corner1 = Vec3D {
                x: intersection.corner2.x + 1,
                y: which.corner1.y,
                z: which.corner1.z,
            };
            let corner2 = which.corner2;
            out.push(Step {
                corner1,
                corner2,
                action: which.action,
            });

            // 2: Get the region left (-x) of intersection region
            let which = if self.corner1.x < other.corner1.x {
                self
            } else {
                other
            };
            let corner1 = which.corner1;
            let corner2 = Vec3D {
                x: intersection.corner1.x - 1,
                y: which.corner2.y,
                z: which.corner2.z,
            };
            out.push(Step {
                corner1,
                corner2,
                action: which.action,
            });

            // 3: Get the region above (+y) intersection region
            let which = if self.corner2.y > other.corner2.y {
                self
            } else {
                other
            };
            let corner1 = Vec3D {
                x: intersection.corner1.x,
                y: intersection.corner2.y + 1,
                z: which.corner1.z,
            };
            let corner2 = Vec3D {
                x: intersection.corner2.x,
                y: which.corner2.y,
                z: which.corner2.z,
            };
            out.push(Step {
                corner1,
                corner2,
                action: which.action,
            });

            // 4: Get the region below (-y) of intersection region
            let which = if self.corner1.y < other.corner1.y {
                self
            } else {
                other
            };
            let corner1 = Vec3D {
                x: intersection.corner1.x,
                y: which.corner1.y,
                z: which.corner1.z,
            };
            let corner2 = Vec3D {
                x: intersection.corner2.x,
                y: intersection.corner1.y - 1,
                z: which.corner2.z,
            };
            out.push(Step {
                corner1,
                corner2,
                action: which.action,
            });

            // 5: Get the region in front of (+z) intersection region
            let corner1 = Vec3D {
                x: intersection.corner1.x,
                y: intersection.corner1.y,
                z: intersection.corner2.z + 1,
            };
            let which = if self.corner2.z > other.corner2.z {
                self
            } else {
                other
            };
            let corner2 = Vec3D {
                x: intersection.corner2.x,
                y: intersection.corner2.y,
                z: which.corner2.z,
            };
            out.push(Step {
                corner1,
                corner2,
                action: which.action,
            });

            // 6: Get the region behind (-z) intersection region
            let which = if self.corner1.z < other.corner1.z {
                self
            } else {
                other
            };
            let corner1 = Vec3D {
                x: intersection.corner1.x,
                y: intersection.corner1.y,
                z: which.corner1.z,
            };
            let corner2 = Vec3D {
                x: intersection.corner2.x,
                y: intersection.corner2.y,
                z: intersection.corner1.z - 1,
            };
            out.push(Step {
                corner1,
                corner2,
                action: which.action,
            });
            out
        } else {
            vec![*self, *other]
        }
    }
}

impl Display for Step {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "{} x: {} - {}, y: {} - {}, z: {} - {}, volume: {}",
            if self.action == Action::Off {
                "OFF"
            } else {
                "ON"
            },
            self.corner1.x,
            self.corner2.x,
            self.corner1.y,
            self.corner2.y,
            self.corner1.z,
            self.corner2.z,
            self.volume()
        )
    }
}

fn read_contents(cont: &str) -> (i64, i64) {
    let steps = cont.lines().map(Step::new).collect::<Vec<_>>();
    // In part1 we should only
    let steps_part1 = steps
        .iter()
        .filter(|step| {
            step.corner1.x <= 50
                && step.corner1.x >= -50
                && step.corner1.y <= 50
                && step.corner1.y >= -50
                && step.corner1.z <= 50
                && step.corner1.z >= -50
        })
        .copied()
        .collect::<Vec<_>>();
    let part1 = get_full(&steps_part1);
    let part1_fast = get_fast(&steps_part1);
    assert_eq!(part1, part1_fast);
    let part2 = get_fast(&steps);
    (part1, part2)
}

struct ReactorCore {
    regions: Vec<Step>,
    debug: bool,
}

impl ReactorCore {
    fn add_region(&mut self, region: &Step) {
        let mut found_overlap = None;
        for (i, reg) in self.regions.iter().enumerate() {
            if reg.check_overlap(region) {
                if self.debug {
                    println!(
                        "New region\n   {}\n   overlaps with region\n   {}",
                        region, reg
                    );
                }
                found_overlap = Some((i, reg));
                break;
            }
        }
        // Found overlap, create a split set and try adding each subregion separately.
        // This could lead to further splitting
        if let Some((i, reg)) = found_overlap {
            let regions = region.split_regions(reg);
            assert_eq!(regions[0].action, region.action);
            self.regions.remove(i);
            for reg in regions {
                if reg.volume() > 0 {
                    self.add_region(&reg);
                }
            }
        } else {
            // No 0-volume regions should make it to this point
            assert!(region.volume() > 0);
            self.regions.push(*region);
        }
    }

    fn get_total_volume(&self) -> i64 {
        // First check that no regions overlap.
        for (i, reg1) in self.regions.iter().enumerate() {
            for (j, reg2) in self.regions.iter().enumerate() {
                if j >= i {
                    continue;
                }
                if reg1.check_overlap(reg2) {
                    println!("!!!!\n{}\noverlaps with\n{}", reg1, reg2);
                    assert!(!reg1.check_overlap(reg2));
                }
            }
        }
        self.regions
            .iter()
            .map(|r| {
                if r.action == Action::On {
                    r.volume()
                } else {
                    0
                }
            })
            .sum()
    }

    #[allow(dead_code)]
    fn get_cubes(&self) -> BTreeSet<Vec3D> {
        let mut set = BTreeSet::new();
        for reg in self.regions.iter() {
            for x in reg.corner1.x..=reg.corner2.x {
                for y in reg.corner1.y..=reg.corner2.y {
                    for z in reg.corner1.z..=reg.corner2.z {
                        let loc = Vec3D { x, y, z };
                        match reg.action {
                            Action::On => set.insert(loc),
                            Action::Off => set.remove(&loc),
                        };
                    }
                }
            }
        }
        set
    }
}

fn get_full(steps: &[Step]) -> i64 {
    println!("\nPart1: ");
    let mut cubes: BTreeSet<Vec3D> = BTreeSet::new();
    for (i, step) in steps.iter().enumerate() {
        for x in step.corner1.x..=step.corner2.x {
            for y in step.corner1.y..=step.corner2.y {
                for z in step.corner1.z..=step.corner2.z {
                    let loc = Vec3D { x, y, z };
                    match step.action {
                        Action::On => cubes.insert(loc),
                        Action::Off => cubes.remove(&loc),
                    };
                }
            }
        }
        let volume = cubes.len() as i64;
        println!("{} / {}, volume: {}", i + 1, steps.len(), volume);
    }
    cubes.len() as i64
}

fn get_fast(steps: &[Step]) -> i64 {
    let mut reactor_core = ReactorCore {
        regions: Vec::new(),
        debug: false,
    };
    for step in steps {
        //println!("Add region with volume {}", step.volume());
        reactor_core.add_region(step);
        reactor_core.regions.retain(|r| r.action == Action::On);
    }
    reactor_core.get_total_volume()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn step() {
        let a = Step::new("on x=10..12,y=10..12,z=10..12");
        let b = Step::new("on x=13..15,y=10..12,z=10..12");
        let c = Step::new("on x=12..15,y=10..12,z=10..12");
        assert!(!a.check_overlap(&b));
        assert!(a.check_overlap(&c));

        let a = Step::new("on x=0..6,y=0..6,z=0..6");
        let b = Step::new("off x=2..4,y=2..4,z=2..4"); // B is fully inside a
        assert!(b.fully_inside(&a));
        assert!(!a.fully_inside(&b));

        // a is applied on top of b
        // Whatever b was no longer matters
        let regs = a.split_regions(&b);
        assert_eq!(regs.len(), 1);
        assert_eq!(regs[0], a);

        let regs = b.split_regions(&a);
        // Intersection is "off", everything else is "on"
        let intersection = Step::new("off x=2..4,y=2..4,z=2..4");
        // Intersection should be the first element
        assert_eq!(regs[0], intersection);

        // Positive x segment should be the next, this comes from a
        let pos_x = Step::new("on x=5..6,y=0..6,z=0..6");
        assert_eq!(regs[1], pos_x);
        // Negative x segment should be the next, this comes from a
        let neg_x = Step::new("on x=0..1,y=0..6,z=0..6");
        assert_eq!(regs[2], neg_x);

        // Positive y segment should be the next
        let pos_y = Step::new("on x=2..4,y=5..6,z=0..6");
        assert_eq!(regs[3], pos_y);
        // Negative y segment should be the next
        let neg_y = Step::new("on x=2..4,y=0..1,z=0..6");
        assert_eq!(regs[4], neg_y);

        // Positive z segment should be next
        let pos_z = Step::new("on x=2..4,y=2..4,z=5..6");
        assert_eq!(regs[5], pos_z);
        let neg_z = Step::new("on x=2..4,y=2..4,z=0..1");
        assert_eq!(regs[6], neg_z);

        let a = Step::new("on x=0..6,y=2..4,z=2..4");
        let b = Step::new("off x=2..4,y=0..6,z=2..4");
        let regs = b.split_regions(&a);
        let intersection = Step::new("off x=2..4,y=2..4,z=2..4");
        assert_eq!(regs[0], intersection);

        // Positive x segment should be the next
        let pos_x = Step::new("on x=5..6,y=2..4,z=2..4");
        assert_eq!(regs[1], pos_x);
        // Negative x segment should be the next
        let neg_x = Step::new("on x=0..1,y=2..4,z=2..4");
        assert_eq!(regs[2], neg_x);

        // Positive y segment should be the next
        let pos_y = Step::new("off x=2..4,y=5..6,z=2..4");
        assert_eq!(regs[3], pos_y);
        // Negative y segment should be the next
        let neg_y = Step::new("off x=2..4,y=0..1,z=2..4");
        assert_eq!(regs[4], neg_y);

        // Positive z segment should have 0 volume
        assert_eq!(regs[5].volume(), 0);
        // Negative z segment should have 0 volume
        assert_eq!(regs[6].volume(), 0);

        let a = Step::new("on x=0..6,y=2..4,z=0..6");
        let b = Step::new("off x=2..4,y=0..6,z=2..4");

        // B comes after
        let regs = b.split_regions(&a);
        let intersection = Step::new("off x=2..4,y=2..4,z=2..4");
        assert_eq!(regs[0], intersection);

        // Positive x segment should be the next
        let pos_x = Step::new("on x=5..6,y=2..4,z=0..6");
        assert_eq!(regs[1], pos_x);
        // Negative x segment should be the next
        let neg_x = Step::new("on x=0..1,y=2..4,z=0..6");
        assert_eq!(regs[2], neg_x);

        // Positive y segment should be the next
        let pos_y = Step::new("off x=2..4,y=5..6,z=2..4");
        assert_eq!(regs[3], pos_y);
        // Negative y segment should be the next
        let neg_y = Step::new("off x=2..4,y=0..1,z=2..4");
        assert_eq!(regs[4], neg_y);

        // Positive z segment should be next
        let pos_z = Step::new("on x=2..4,y=2..4,z=5..6");
        assert_eq!(regs[5], pos_z);

        // Negative z segment should be next
        let neg_z = Step::new("on x=2..4,y=2..4,z=0..1");
        assert_eq!(regs[6], neg_z);
    }

    #[test]
    fn part1() {
        let a = "on x=10..12,y=10..12,z=10..12
on x=11..13,y=11..13,z=11..13
off x=9..11,y=9..11,z=9..11
on x=10..10,y=10..10,z=10..10";
        assert_eq!(read_contents(&a).0, 39);

        let b = "on x=-20..26,y=-36..17,z=-47..7
on x=-20..33,y=-21..23,z=-26..28
on x=-22..28,y=-29..23,z=-38..16
on x=-46..7,y=-6..46,z=-50..-1
on x=-49..1,y=-3..46,z=-24..28
on x=2..47,y=-22..22,z=-23..27
on x=-27..23,y=-28..26,z=-21..29
on x=-39..5,y=-6..47,z=-3..44
on x=-30..21,y=-8..43,z=-13..34
on x=-22..26,y=-27..20,z=-29..19
off x=-48..-32,y=26..41,z=-47..-37
on x=-12..35,y=6..50,z=-50..-2
off x=-48..-32,y=-32..-16,z=-15..-5
on x=-18..26,y=-33..15,z=-7..46
off x=-40..-22,y=-38..-28,z=23..41
on x=-16..35,y=-41..10,z=-47..6
off x=-32..-23,y=11..30,z=-14..3
on x=-49..-5,y=-3..45,z=-29..18
off x=18..30,y=-20..-8,z=-3..13
on x=-41..9,y=-7..43,z=-33..15
on x=-54112..-39298,y=-85059..-49293,z=-27449..7877
on x=967..23432,y=45373..81175,z=27513..53682";
        assert_eq!(read_contents(&b).0, 590784);
    }

    #[test]
    fn part2() {
        let mut a = "on x=10..12,y=10..12,z=10..12
on x=11..13,y=11..13,z=11..13"
            .to_owned();
        //assert_eq!(read_contents(&a).0, 46);

        a.push_str("\noff x=9..11,y=9..11,z=9..11");
        //assert_eq!(read_contents(&a).0, 38);
        assert_eq!(read_contents(&a).1, 38);

        a.push_str("\non x=10..10,y=10..10,z=10..10");
        //a += "off x=10..10,y=10..10,z=10..10";
        assert_eq!(read_contents(&a).0, 39);
        assert_eq!(read_contents(&a).1, 39);

        let c = "on x=-5..47,y=-31..22,z=-19..33
on x=-44..5,y=-27..21,z=-14..35
on x=-49..-1,y=-11..42,z=-10..38
on x=-20..34,y=-40..6,z=-44..1
off x=26..39,y=40..50,z=-2..11
on x=-41..5,y=-41..6,z=-36..8
off x=-43..-33,y=-45..-28,z=7..25
on x=-33..15,y=-32..19,z=-34..11
off x=35..47,y=-46..-34,z=-11..5
on x=-14..36,y=-6..44,z=-16..29
on x=-57795..-6158,y=29564..72030,z=20435..90618
on x=36731..105352,y=-21140..28532,z=16094..90401
on x=30999..107136,y=-53464..15513,z=8553..71215
on x=13528..83982,y=-99403..-27377,z=-24141..23996
on x=-72682..-12347,y=18159..111354,z=7391..80950
on x=-1060..80757,y=-65301..-20884,z=-103788..-16709
on x=-83015..-9461,y=-72160..-8347,z=-81239..-26856
on x=-52752..22273,y=-49450..9096,z=54442..119054
on x=-29982..40483,y=-108474..-28371,z=-24328..38471
on x=-4958..62750,y=40422..118853,z=-7672..65583
on x=55694..108686,y=-43367..46958,z=-26781..48729
on x=-98497..-18186,y=-63569..3412,z=1232..88485
on x=-726..56291,y=-62629..13224,z=18033..85226
on x=-110886..-34664,y=-81338..-8658,z=8914..63723
on x=-55829..24974,y=-16897..54165,z=-121762..-28058
on x=-65152..-11147,y=22489..91432,z=-58782..1780
on x=-120100..-32970,y=-46592..27473,z=-11695..61039
on x=-18631..37533,y=-124565..-50804,z=-35667..28308
on x=-57817..18248,y=49321..117703,z=5745..55881
on x=14781..98692,y=-1341..70827,z=15753..70151
on x=-34419..55919,y=-19626..40991,z=39015..114138
on x=-60785..11593,y=-56135..2999,z=-95368..-26915
on x=-32178..58085,y=17647..101866,z=-91405..-8878
on x=-53655..12091,y=50097..105568,z=-75335..-4862
on x=-111166..-40997,y=-71714..2688,z=5609..50954
on x=-16602..70118,y=-98693..-44401,z=5197..76897
on x=16383..101554,y=4615..83635,z=-44907..18747
off x=-95822..-15171,y=-19987..48940,z=10804..104439
on x=-89813..-14614,y=16069..88491,z=-3297..45228
on x=41075..99376,y=-20427..49978,z=-52012..13762
on x=-21330..50085,y=-17944..62733,z=-112280..-30197
on x=-16478..35915,y=36008..118594,z=-7885..47086
off x=-98156..-27851,y=-49952..43171,z=-99005..-8456
off x=2032..69770,y=-71013..4824,z=7471..94418
on x=43670..120875,y=-42068..12382,z=-24787..38892
off x=37514..111226,y=-45862..25743,z=-16714..54663
off x=25699..97951,y=-30668..59918,z=-15349..69697
off x=-44271..17935,y=-9516..60759,z=49131..112598
on x=-61695..-5813,y=40978..94975,z=8655..80240
off x=-101086..-9439,y=-7088..67543,z=33935..83858
off x=18020..114017,y=-48931..32606,z=21474..89843
off x=-77139..10506,y=-89994..-18797,z=-80..59318
off x=8476..79288,y=-75520..11602,z=-96624..-24783
on x=-47488..-1262,y=24338..100707,z=16292..72967
off x=-84341..13987,y=2429..92914,z=-90671..-1318
off x=-37810..49457,y=-71013..-7894,z=-105357..-13188
off x=-27365..46395,y=31009..98017,z=15428..76570
off x=-70369..-16548,y=22648..78696,z=-1892..86821
on x=-53470..21291,y=-120233..-33476,z=-44150..38147
off x=-93533..-4276,y=-16170..68771,z=-104985..-24507";

        assert_eq!(read_contents(&c).0, 474140);
        assert_eq!(read_contents(&c).1, 2758514936282235);
    }
}
