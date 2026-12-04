use clap::Parser;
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

fn read_contents(cont: &str) -> (i64, i64) {
    let barcodes = cont
        .lines()
        .map(|s| s.chars().collect::<Vec<char>>())
        .collect::<Vec<_>>();
    let part1 = barcodes.iter().map(|s| get_shortest(s)).sum();

    // In part2 we need to find and instruction that generates the full input file.
    // Combine all rows into a single vector
    let combined = barcodes.iter().flatten().copied().collect::<Vec<char>>();
    let part2 = get_shortest(&combined);
    (part1, part2)
}

fn get_shortest(barcode: &[char]) -> i64 {
    let n = barcode.len();
    let chars = barcode
        .iter()
        .filter_map(|c| if *c == '?' { None } else { Some(*c) })
        .collect::<BTreeSet<char>>();
    if chars.len() <= 1 {
        // Only single or no named color.
        // Repeating just that single instruction will be enough
        return 1;
    }

    // Test different size instructions. The length must be at least the number of unique colors
    // And at most the length of the full barcode
    for l in chars.len()..n {
        let mut instruction = barcode[..l].to_owned();
        //println!("Test instrcuction: {instruction:?}");
        let mut found = true;
        for (i, c) in instruction.iter_mut().enumerate() {
            //println!("  Test index {i}");
            for j in 1..n {
                //println!("    j: {j}");
                match barcode.get(i + j * l) {
                    None => break,
                    Some(cc) if c == &'?' => {
                        //println!("      Replace index {i} with {cc}");
                        *c = *cc;
                        continue;
                    }
                    Some(cc) if cc == &'?' || cc == c => {
                        continue;
                    }
                    _ => {
                        found = false;
                        break;
                    }
                }
            }
            if !found {
                break;
            }
        }
        if found {
            println!(
                "Found list:\n{}\nfor barcode:\n{}\n",
                instruction.iter().collect::<String>(),
                barcode.iter().collect::<String>()
            );
            return l as i64;
        }
    }
    // Couldn't find a shorter instruction
    // The only method is to give the full barcode as instruction
    n as i64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1() {
        assert_eq!(read_contents(&"???").0, 1);
        assert_eq!(read_contents(&"??b?????").0, 1);
        assert_eq!(read_contents(&"rgbrgbrgb").0, 3);
        assert_eq!(read_contents(&"o??v???y").0, 5);
        assert_eq!(read_contents(&"??bg?v??").0, 4);
        assert_eq!(read_contents(&"??r???o").0, 3); // For exampl oor

        let a = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";
        assert_eq!(read_contents(&a).0, 16);
    }

    #[test]
    fn part2() {
        let a = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";
        assert_eq!(read_contents(&a).1, 16);
    }
}
