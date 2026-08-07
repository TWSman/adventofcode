use clap::Parser;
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
    println!("Execution lasted {:.2?}", elapsed);
}

fn read_contents(cont: &str) -> (i64, i64) {
    let full_message = cont.chars().filter_map(hex_to_binary).collect::<String>();
    let (main_packet, _) = Packet::new(&full_message);
    main_packet.print_tree(0);
    let part1 = main_packet.version_sum();
    let part2 = main_packet.get_value();
    (part1, part2)
}

fn hex_to_binary(hex: char) -> Option<String> {
    let mut binary_string = String::new();
    let binary = match hex {
        '0' => "0000",
        '1' => "0001",
        '2' => "0010",
        '3' => "0011",
        '4' => "0100",
        '5' => "0101",
        '6' => "0110",
        '7' => "0111",
        '8' => "1000",
        '9' => "1001",
        'A' | 'a' => "1010",
        'B' | 'b' => "1011",
        'C' | 'c' => "1100",
        'D' | 'd' => "1101",
        'E' | 'e' => "1110",
        'F' | 'f' => "1111",
        _ => return None, // Invalid character
    };
    binary_string.push_str(binary);
    Some(binary_string)
}

#[derive(Debug, Eq, PartialEq)]
enum PacketType {
    Sum,     // 0
    Product, // 1
    Minimum, // 2
    Maximum, // 3
    Literal, // 4
    Greater, // 5
    Less,    // 6
    Equal,   // 7
}

impl PacketType {
    fn new(ln: &str) -> Self {
        match usize::from_str_radix(ln, 2) {
            Ok(0) => PacketType::Sum,
            Ok(1) => PacketType::Product,
            Ok(2) => PacketType::Minimum,
            Ok(3) => PacketType::Maximum,
            Ok(4) => PacketType::Literal,
            Ok(5) => PacketType::Greater,
            Ok(6) => PacketType::Less,
            Ok(7) => PacketType::Equal,
            Ok(x) => panic!("Unknown packet type {x}"),
            Err(_) => panic!("Cant parse {}", &ln[3..6]),
        }
    }
}

#[derive(Debug)]
struct Packet {
    version: usize,
    packet_type: PacketType,
    sub_packets: Vec<Packet>,
    literal: Option<i64>,
}

impl Packet {
    fn new(ln: &str) -> (Self, String) {
        /* Read a string into packet and 
        *  return the remainder
        */

        // First three bits are the version
        let version = usize::from_str_radix(&ln[..3], 2).unwrap();
        // Next three bits are the packet type
        let packet_type = PacketType::new(&ln[3..6]);
        let mut remainder;
        let mut sub_packets = Vec::new();
        let literal = if packet_type == PacketType::Literal {
            // Literals are encoded in blocks of 5 bits.
            // First bit in the block denotes if the value continues in the next block
            // Remaining 4 bits are the value
            let mut i = 6;
            let mut val = String::new();
            loop {
                let tmp = &ln[i + 1..i + 5];
                val += tmp;
                if ln[i..i + 1] == *"0" {
                    // Any part that was not read will be part of the next sub packet
                    remainder = ln[i + 5..].to_string();
                    break;
                }
                i += 5;
            }
            Some(i64::from_str_radix(&val, 2).unwrap())
        } else {
            // For operator types, the next bit defines the length type
            if &ln[6..7] == "0" {
                // With length type 0 the next 15 bits give the length of the sub packets
                let len = usize::from_str_radix(&ln[7..22], 2).unwrap();
                let mut content = ln[22..22 + len].to_string();
                remainder = ln[22 + len..].to_string();

                // Continue until the content has been read
                while !content.is_empty() {
                    let (sub_packet, rem) = Packet::new(&content);
                    sub_packets.push(sub_packet);
                    content = rem.to_string();
                }
            } else {
                // With length type 1 the next 11 bits give the number of sub packets
                let count = usize::from_str_radix(&ln[7..18], 2).unwrap();
                remainder = ln[18..].to_string();

                // Continue until we have read the indicated amount of packets
                while sub_packets.len() < count {
                    let (sub_packet, rem) = Packet::new(&remainder);
                    sub_packets.push(sub_packet);
                    remainder = rem.to_string();
                }
            }
            None
        };
        (
            Self {
                version,
                packet_type,
                sub_packets,
                literal,
            },
            remainder,
        )
    }

    fn version_sum(&self) -> i64 {
        let mut sum = self.version as i64;
        for sub_packet in &self.sub_packets {
            sum += sub_packet.version_sum()
        }
        sum
    }

    fn print_tree(&self, indent: usize) {
        for _ in 0..indent {
            print!(" ");
        }
        match self.packet_type {
            PacketType::Literal => {
                println!("{}", self.literal.unwrap());
                return;
            }
            PacketType::Sum => println!("Sum:"),
            PacketType::Product => println!("Product:"),
            PacketType::Maximum => println!("Maximum:"),
            PacketType::Minimum => println!("Minimum:"),
            PacketType::Greater => println!("Greater:"),
            PacketType::Less => println!("Less:"),
            PacketType::Equal => println!("Equal:"),
        }
        for sub_packet in &self.sub_packets {
            sub_packet.print_tree(indent + 3);
        }
        for _ in 0..(indent + 3) {
            print!(" ");
        }
        println!("= {}", self.get_value());
    }

    fn get_value(&self) -> i64 {
        match self.packet_type {
            PacketType::Literal => self.literal.unwrap(),
            PacketType::Sum => self.sub_packets.iter().map(|c| c.get_value()).sum(),
            PacketType::Product => self.sub_packets.iter().map(|c| c.get_value()).product(),
            PacketType::Maximum => self
                .sub_packets
                .iter()
                .map(|c| c.get_value())
                .max()
                .unwrap(),
            PacketType::Minimum => self
                .sub_packets
                .iter()
                .map(|c| c.get_value())
                .min()
                .unwrap(),
            PacketType::Greater => {
                assert_eq!(self.sub_packets.len(), 2);
                if self.sub_packets[0].get_value() > self.sub_packets[1].get_value() {
                    1
                } else {
                    0
                }
            }
            PacketType::Less => {
                assert_eq!(self.sub_packets.len(), 2);
                if self.sub_packets[0].get_value() < self.sub_packets[1].get_value() {
                    1
                } else {
                    0
                }
            }
            PacketType::Equal => {
                assert_eq!(self.sub_packets.len(), 2);
                if self.sub_packets[0].get_value() == self.sub_packets[1].get_value() {
                    1
                } else {
                    0
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1() {
        let a = "D2FE28";
        assert_eq!(read_contents(&a).0, 6);

        let a = "010100000011001000001000110000011";
        let (packet, rem) = Packet::new(&a.to_string());
        assert_eq!(rem, "1001000001000110000011");

        let a = "EE00D40C823060";
        let a = "111011100000000011010100000011001000001000110000011";
        let (packet, _) = Packet::new(&a.to_string());
        assert_eq!(packet.version, 7);
        assert_eq!(packet.sub_packets.len(), 3);
        assert_eq!(packet.version_sum(), 7 + 2 + 4 + 1);

        let a = "8A004A801A8002F478";
        assert_eq!(read_contents(&a).0, 16);

        let a = "620080001611562C8802118E34";
        assert_eq!(read_contents(&a).0, 12);

        let a = "C0015000016115A2E0802F182340";
        assert_eq!(read_contents(&a).0, 23);

        let a = "A0016C880162017C3686B18A3D4780";
        assert_eq!(read_contents(&a).0, 31);
    }

    #[test]
    fn part2() {
        let a = "C200B40A82";
        // 110 000 1 00000000010_110 100 00001_010 100 0001
        //   6   0 1           2   6   4     1
        assert_eq!(read_contents(&a).1, 3);

        let a = "04005AC33890";
        assert_eq!(read_contents(&a).1, 54);

        let a = "880086C3E88112";
        assert_eq!(read_contents(&a).1, 7);

        let a = "CE00C43D881120";
        assert_eq!(read_contents(&a).1, 9);

        let a = "D8005AC2A8F0";
        assert_eq!(read_contents(&a).1, 1);

        let a = "F600BC2D8F";
        assert_eq!(read_contents(&a).1, 0);

        let a = "9C005AC2F8F0";
        assert_eq!(read_contents(&a).1, 0);

        let a = "9C0141080250320F1802104A08";
        assert_eq!(read_contents(&a).1, 1);
    }
}
