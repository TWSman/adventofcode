#[macro_use]
extern crate num_derive;

use core::fmt;
use num_traits::FromPrimitive;
use std::fmt::Display;
use std::ops::{Add, Mul, Sub, Div};
use strum_macros::EnumIter; // 0.17.1
//
#[derive(Debug, Clone, Copy, Eq, PartialEq, EnumIter, FromPrimitive, Hash, Ord, PartialOrd)]
pub enum Dir {
    N,
    E,
    S,
    W,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, EnumIter)]
pub enum Diag {
    NE,
    SE,
    SW,
    NW,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, EnumIter)]
pub enum AllDir {
    N,
    NE,
    E,
    SE,
    S,
    SW,
    W,
    NW,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq, EnumIter)]
pub enum Dir3D {
    N, // Positive y
    E, // Positive x
    S,
    W,
    U, // Positive z
    D,
}

impl AllDir {
    pub fn iterator() -> impl Iterator<Item = AllDir> {
        [
            AllDir::N,
            AllDir::NE,
            AllDir::E,
            AllDir::SE,
            AllDir::S,
            AllDir::SW,
            AllDir::W,
            AllDir::NW,
        ]
        .iter()
        .copied()
    }

    pub const fn get_dir(self) -> (i64, i64) {
        match self {
            Self::NW => (-1, -1),
            Self::N => (0, -1),
            Self::NE => (1, -1),
            Self::E => (1, 0),
            Self::SE => (1, 1),
            Self::S => (0, 1),
            Self::SW => (-1, 1),
            Self::W => (-1, 0),
        }
    }
    pub const fn get_dir_true(self) -> (i64, i64) {
        match self {
            Self::NW => (-1, 1),
            Self::N => (0, 1),
            Self::NE => (1, 1),
            Self::E => (1, 0),
            Self::SE => (1, -1),
            Self::S => (0, -1),
            Self::SW => (-1, -1),
            Self::W => (-1, 0),
        }
    }

    pub const fn get_dir_true_vec(self) -> Vec2D {
        match self {
            Self::N => Vec2D { x: 0, y: 1 },
            Self::NE => Vec2D { x: 1, y: 1 },
            Self::E => Vec2D { x: 1, y: 0 },
            Self::SE => Vec2D { x: 1, y: -1 },
            Self::S => Vec2D { x: 0, y: -1 },
            Self::SW => Vec2D { x: -1, y: -1 },
            Self::W => Vec2D { x: -1, y: 0 },
            Self::NW => Vec2D { x: -1, y: 1 },
        }
    }
}

impl Diag {
    pub const fn get_dir(self) -> (i64, i64) {
        match self {
            Self::NE => (1, -1),
            Self::SE => (1, 1),
            Self::SW => (-1, 1),
            Self::NW => (-1, -1),
        }
    }

    pub const fn get_dir_true(self) -> (i64, i64) {
        // Alternate version with y increasing upwards (North is +y)
        match self {
            Self::NE => (1, 1),
            Self::SE => (1, -1),
            Self::SW => (-1, -1),
            Self::NW => (-1, 1),
        }
    }
}

impl Display for Dir {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Dir::N => write!(f, "^"),
            Dir::S => write!(f, "v"),
            Dir::W => write!(f, "<"),
            Dir::E => write!(f, ">"),
        }
    }
}

impl Dir3D {
    pub fn new(c: char) -> Self {
        match c {
            '^' => Self::N,
            'v' => Self::S,
            '<' => Self::W,
            '>' => Self::E,
            'U' => Self::U,
            'D' => Self::D,
            _ => panic!("Unknown character"),
        }
    }

    pub const fn get_dir_true(self) -> (i64, i64, i64) {
        // Alternate version with y increasing upwards (North is +y)
        match self {
            Self::E => (1, 0, 0),
            Self::W => (-1, 0, 0),
            Self::N => (0, 1, 0),
            Self::S => (0, -1, 0),
            Self::U => (0, 0, 1),
            Self::D => (0, 0, -1),
        }
    }

    pub const fn get_dir_true_vec(self) -> Vec3D {
        match self {
            Self::N => Vec3D { x: 0, y: 1, z: 0 },
            Self::E => Vec3D { x: 1, y: 0, z: 0 },
            Self::S => Vec3D { x: 0, y: -1, z: 0 },
            Self::W => Vec3D { x: -1, y: 0, z: 0 },
            Self::U => Vec3D { x: 0, y: 0, z: 1 },
            Self::D => Vec3D { x: 0, y: 0, z: -1 },
        }
    }

    pub const fn get_char(self) -> char {
        match self {
            Self::N => '^',
            Self::E => '>',
            Self::S => 'v',
            Self::W => '<',
            Self::U => 'U',
            Self::D => 'D',
        }
    }

    pub fn opposite(self) -> Self {
        match self {
            Self::N => Self::S,
            Self::S => Self::N,
            Self::E => Self::W,
            Self::W => Self::E,
            Self::U => Self::D,
            Self::D => Self::U,
        }
    }
}

impl Dir {
    pub fn new(c: char) -> Self {
        match c {
            '^' => Dir::N,
            'v' => Dir::S,
            '<' => Dir::W,
            '>' => Dir::E,
            _ => panic!("Unknown character"),
        }
    }
    pub const fn get_dir(self) -> (i64, i64) {
        match self {
            Self::N => (0, -1),
            Self::E => (1, 0),
            Self::S => (0, 1),
            Self::W => (-1, 0),
        }
    }

    pub const fn get_dir_true(self) -> (i64, i64) {
        // Alternate version with y increasing upwards (North is +y)
        match self {
            Self::N => (0, 1),
            Self::E => (1, 0),
            Self::S => (0, -1),
            Self::W => (-1, 0),
        }
    }

    pub const fn get_dir_true_vec(self) -> Vec2D {
        match self {
            Self::N => Vec2D { x: 0, y: 1 },
            Self::E => Vec2D { x: 1, y: 0 },
            Self::S => Vec2D { x: 0, y: -1 },
            Self::W => Vec2D { x: -1, y: 0 },
        }
    }

    pub const fn get_char(self) -> char {
        match self {
            Self::N => '^',
            Self::E => '>',
            Self::S => 'v',
            Self::W => '<',
        }
    }

    pub fn opposite(self) -> Self {
        FromPrimitive::from_u8((self as u8 + 2) % 4).unwrap()
    }

    pub fn cw(self) -> Self {
        FromPrimitive::from_u8((self as u8 + 1) % 4).unwrap()
    }
    pub fn ccw(self) -> Self {
        FromPrimitive::from_u8((self as u8 + 3) % 4).unwrap()
    }

    pub fn iterator() -> impl Iterator<Item = Dir> {
        [Dir::N, Dir::E, Dir::S, Dir::W].iter().copied()
    }
}

#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
pub struct Vec2D {
    pub x: i64,
    pub y: i64,
}

impl Vec2D {
    pub fn new(x: i64, y: i64) -> Self {
        Self { x, y }
    }

    pub fn from_string(ln: &str) -> Self {
        // Convert string with form x,y to Vec2D
        let (x, y) = ln.split_once(',').expect(&format!("Line '{}' is not valid", &ln));
        Self {
            x: x.trim().parse::<i64>().expect("{x} is not valid x coordinate"),
            y: y.trim().parse::<i64>().expect("{y} is not valid y coordinate"),
        }
    }

    pub fn manhattan(&self, other: &Self) -> i64 {
        (self.x - other.x).abs() + (self.y - other.y).abs()
    }

    pub fn distance_to_y(&self, y: i64) -> i64 {
        (self.y - y).abs()
    }
}

impl Mul<i64> for Vec2D {
    type Output = Vec2D;
    fn mul(self, rhs: i64) -> Self::Output {
        Vec2D {
            x: self.x * rhs,
            y: self.y * rhs,
        }
    }
}

impl Div<i64> for Vec2D {
    type Output = Vec2D;
    fn div(self, rhs: i64) -> Self::Output {
        Vec2D {
            x: self.x / rhs,
            y: self.y / rhs,
        }
    }
}

impl Add for Vec2D {
    type Output = Vec2D;

    fn add(self, rhs: Vec2D) -> Vec2D {
        Vec2D {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl Add<(i64, i64)> for Vec2D {
    type Output = Vec2D;

    fn add(self, rhs: (i64, i64)) -> Vec2D {
        Vec2D {
            x: self.x + rhs.0,
            y: self.y + rhs.1,
        }
    }
}

impl Sub for Vec2D {
    type Output = Vec2D;
    fn sub(self, rhs: Vec2D) -> Vec2D {
        Vec2D {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}

impl PartialOrd for Vec2D {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Vec2D {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        match self.y.cmp(&other.y) {
            std::cmp::Ordering::Equal => self.x.cmp(&other.x),
            ord => ord,
        }
    }
}

impl PartialOrd for Vec3D {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Vec3D {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.x
            .cmp(&other.x)
            .then(self.y.cmp(&other.y))
            .then(self.z.cmp(&other.z))
    }
}

impl fmt::Display for Vec2D {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
pub struct Vec3D {
    pub x: i64,
    pub y: i64,
    pub z: i64,
}

impl Vec3D {
    pub fn new(x: i64, y: i64, z: i64) -> Self {
        Self { x, y, z }
    }

    pub fn from_string(ln: &str) -> Self {
        // Convert string with form x,y,z to Vec2D
        let vec = ln.split(',').collect::<Vec<_>>();
        assert_eq!(vec.len(), 3);
        Self {
            x: vec[0].trim().parse::<i64>().unwrap(),
            y: vec[1].trim().parse::<i64>().unwrap(),
            z: vec[2].trim().parse::<i64>().unwrap(),
        }
    }

    pub fn manhattan(&self, other: &Self) -> i64 {
        (self.x - other.x).abs() + (self.y - other.y).abs() + (self.z - other.z).abs()
    }

    pub fn dot(&self, other: &Self) -> i64 {
        // Dot product of two vectors
        self.x * other.x + self.y * other.y + self.z * other.z
    }

    pub fn rotate(&self, axis: Dir3D) -> Vec3D {
        match axis {
            Dir3D::N => Vec3D { // Positive y
                x: self.z,
                y: self.y,
                z: -self.x,
            },
            Dir3D::S => Vec3D { // negative y
                x: -self.z,
                y: self.y,
                z: self.x,
            },
            Dir3D::E => Vec3D { // Positive x
                x: self.x,
                y: -self.z,
                z: self.y,
            },
            Dir3D::W => Vec3D { // Negative x
                x: self.x,
                y: self.z,
                z: -self.y,
            },
            Dir3D::U => Vec3D { // Positive z
                x: -self.y,
                y: self.x,
                z: self.z,
            },
            Dir3D::D => Vec3D { // negative z
                x: self.y,
                y: -self.x,
                z: self.z,
            },
        }
    }
}

impl Mul<i64> for Vec3D {
    type Output = Vec3D;
    fn mul(self, rhs: i64) -> Self::Output {
        Vec3D {
            x: self.x * rhs,
            y: self.y * rhs,
            z: self.z * rhs,
        }
    }
}

impl Add for Vec3D {
    type Output = Vec3D;
    fn add(self, rhs: Vec3D) -> Vec3D {
        Vec3D {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
            z: self.z + rhs.z,
        }
    }
}

impl Sub for Vec3D {
    type Output = Vec3D;
    fn sub(self, rhs: Vec3D) -> Vec3D {
        Vec3D {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
            z: self.z - rhs.z,
        }
    }
}

impl fmt::Display for Vec3D {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "({}, {}, {})", self.x, self.y, self.z)
    }
}

#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
pub struct Vec4D {
    pub x: i64,
    pub y: i64,
    pub z: i64,
    pub t: i64,
}

impl Vec4D {
    pub fn new(x: i64, y: i64, z: i64, t: i64) -> Self {
        Self { x, y, z, t }
    }

    pub fn from_string(ln: &str) -> Self {
        // Convert string with form x,y,z to Vec2D
        let vec = ln.split(',').collect::<Vec<_>>();
        Self {
            x: vec[0].trim().parse::<i64>().unwrap(),
            y: vec[1].trim().parse::<i64>().unwrap(),
            z: vec[2].trim().parse::<i64>().unwrap(),
            t: vec[3].trim().parse::<i64>().unwrap(),
        }
    }

    pub fn manhattan(&self, other: &Self) -> i64 {
        (self.x - other.x).abs()
            + (self.y - other.y).abs()
            + (self.z - other.z).abs()
            + (self.t - other.t).abs()
    }

    pub fn dot(&self, other: &Self) -> i64 {
        // Dot product of two vectors
        self.x * other.x + self.y * other.y + self.z * other.z + self.t * other.t
    }
}

impl Add for Vec4D {
    type Output = Vec4D;
    fn add(self, rhs: Vec4D) -> Vec4D {
        Vec4D {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
            z: self.z + rhs.z,
            t: self.t + rhs.t,
        }
    }
}

impl PartialOrd for Vec4D {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Vec4D {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.x
            .cmp(&other.x)
            .then(self.y.cmp(&other.y))
            .then(self.z.cmp(&other.z))
            .then(self.t.cmp(&other.t))
    }
}

// Struct to keep track of a fraction n / b
#[derive(Debug, Eq, PartialEq, Clone, Copy)]
pub struct Frac {
    pub n: i64,
    pub d: i64,
}

impl fmt::Display for Frac {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        if self.d == 1 {
            write!(f, "{}", self.n)
        } else {
            write!(f, "({} / {})", self.n, self.d)
        }
    }
}

impl Add<i64> for Frac {
    type Output = Frac;
    fn add(self, rhs: i64) -> Self::Output {
        let n = self.n + rhs * self.d;
        let d = self.d;
        let div = if n % d == 0 { d } else { 1 };
        Frac {n: n / div, d: d / div}
    }
}

impl Add<Frac> for Frac {
    type Output = Frac;
    fn add(self, rhs: Frac) -> Self::Output {
        let n = self.n * rhs.d + rhs.n * self.d;
        let d = self.d * rhs.d;
        let div = if n % d == 0 { d } else { 1 };
        Frac {n: n / div, d: d / div}
    }
}

impl Sub<i64> for Frac {
    type Output = Frac;
    fn sub(self, rhs: i64) -> Self::Output {
        let n = self.n - rhs * self.d;
        let d = self.d;
        let div = if n % d == 0 { d } else { 1 };
        Frac {n: n / div, d: d / div}
    }
}

impl Mul<i64> for Frac {
    type Output = Frac;
    fn mul(self, rhs: i64) -> Self::Output {
        let n = self.n * rhs;
        let d = self.d;
        let div = if n % d == 0 { d } else { 1 };
        Frac {n: n / div, d: d / div}
    }
}

impl Mul<Frac> for Frac {
    type Output = Frac;
    fn mul(self, rhs: Frac) -> Self::Output {
        let n = self.n * rhs.n;
        let d = self.d * rhs.d;
        let div = if n % d == 0 { d } else { 1 };
        Frac {n: n / div, d: d / div}
    }
}

impl Div<i64> for Frac {
    type Output = Frac;
    fn div(self, rhs: i64) -> Self::Output {
        let n = self.n;
        let d = self.d * rhs;
        let div = if n % d == 0 { d } else { 1 };
        Frac {n: n / div, d: d / div}
    }
}

impl Div<Frac> for Frac {
    type Output = Frac;
    fn div(self, rhs: Frac) -> Self::Output {
        let n = self.n * rhs.d;
        let d = self.d * rhs.n;
        let div = if n % d == 0 { d } else {1};
        Frac {n: n / div, d: d / div}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        assert_eq!(Dir::N.ccw(), Dir::W);
        assert_eq!(Dir::W.ccw(), Dir::S);
        assert_eq!(Dir::S.ccw(), Dir::E);
        assert_eq!(Dir::E.ccw(), Dir::N);

        assert_eq!(Dir::W.cw(), Dir::N);
        assert_eq!(Dir::N.cw(), Dir::E);
        assert_eq!(Dir::E.cw(), Dir::S);
        assert_eq!(Dir::S.cw(), Dir::W);

        assert_eq!(Dir::W.opposite(), Dir::E);
        assert_eq!(Dir::E.opposite(), Dir::W);
        assert_eq!(Dir::N.opposite(), Dir::S);
        assert_eq!(Dir::S.opposite(), Dir::N);
    }

    #[test]
    fn test_from_string() {
        let a = "-1,2";
        let vec = Vec2D::from_string(a);
        assert_eq!(vec.x, -1);
        assert_eq!(vec.y, 2);

        let a = "1,2,-3";
        let vec = Vec3D::from_string(a);
        assert_eq!(vec.x, 1);
        assert_eq!(vec.y, 2);
        assert_eq!(vec.z, -3);

        let a = "1,2,-3,4";
        let vec = Vec4D::from_string(a);
        assert_eq!(vec.x, 1);
        assert_eq!(vec.y, 2);
        assert_eq!(vec.z, -3);
        assert_eq!(vec.t, 4);
    }

    #[test]
    fn vec2d() {
        let a = Vec2D { x: 10, y: 10 };
        let b = Vec2D { x: 20, y: 20 };
        assert_eq!(a.manhattan(&b), 20);
        assert_eq!(a.manhattan(&a), 0);
        assert_eq!(b.manhattan(&a), 20);

        assert_eq!(a.distance_to_y(20), 10);
        assert_eq!(a.distance_to_y(0), 10);
        assert_eq!(a.distance_to_y(10), 0);

        let a = Vec2D { x: -10, y: -10 };
        let b = Vec2D { x: -20, y: -20 };
        assert_eq!(a.manhattan(&b), 20);
        assert_eq!(a.manhattan(&a), 0);
        assert_eq!(b.manhattan(&a), 20);

        assert_eq!(a + b, Vec2D { x: -30, y: -30 });
        assert_eq!(a - b, Vec2D { x: 10, y: 10 });
        assert_eq!(a * 2, Vec2D { x: -20, y: -20 });
    }

    #[test]
    fn vec4d() {
        let a = Vec4D {
            x: 10,
            y: 10,
            z: 10,
            t: 10,
        };
        let b = Vec4D {
            x: 20,
            y: 20,
            z: 20,
            t: 20,
        };
        let c = Vec4D {
            x: 10,
            y: 10,
            z: 10,
            t: 20,
        };
        assert_eq!(a.manhattan(&b), 40);
        assert_eq!(a.manhattan(&a), 0);
        assert_eq!(b.manhattan(&a), 40);

        assert_eq!(a.manhattan(&c), 10);

        assert_eq!(a.dot(&b), 800);
    }

    #[test]
    fn frac() {
        let a = Frac{n: 5, d: 3};
        assert_eq!(a * 3, Frac{n: 5, d:1});

        assert_eq!(a / 3, Frac{n: 5, d:9});
        assert_eq!(a + 5, Frac{n: 20, d:3});

        let b = Frac{n: 3, d: 5};
        assert_eq!(a * b, Frac{n: 1, d:1});
        assert_eq!(a / b, Frac{n: 25, d:9});

        // 5/3 + 3/5 should be 25/15 + 9/15 = 34/15
        assert_eq!(a+b, Frac{n: 34, d: 15});

    }
}
