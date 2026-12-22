use util::*;

pub mod a;
pub mod b;

pub type IntType = u32;

#[repr(u8)]
#[derive(EnumCount, Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[strum(crate = "util::strum")]
enum WayPoint {
    Red = 0,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl UnsafeFrom<char> for WayPoint {
    fn ufrom(input: char) -> Self {
        match input {
            'r' => Self::Red,
            'o' => Self::Orange,
            'y' => Self::Yellow,
            'g' => Self::Green,
            'b' => Self::Blue,
            'v' => Self::Violet,
            _ => unreachable!(),
        }
    }
}

impl WayPoint {
    fn distance_to(&self, other: &WayPoint) -> IntType {
        ((5 + *other as IntType - *self as IntType) % 6 + 1) as IntType
    }
}

#[cfg(test)]
mod test_a {
    use super::a::run;
    use util::read;

    #[test]
    fn sample() {
        assert_eq!(run(read("src/y26/d02/sample.txt").unwrap()).unwrap(), 30);
    }

    #[test]
    fn offical() {
        assert_eq!(run(read("src/y26/d02/input.txt").unwrap()).unwrap(), 3228);
    }
}

#[cfg(test)]
mod test_b {
    use super::b::run;
    use util::read;

    #[test]
    fn sample() {
        assert_eq!(run("roygbvroygbvroygbv").unwrap(), 103);
    }

    #[test]
    fn offical() {
        assert_eq!(run(read("src/y26/d02/input.txt").unwrap()).unwrap(), 5443);
    }
}
