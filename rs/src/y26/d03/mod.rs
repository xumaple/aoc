use util::grid_vec::*;
use util::*;

pub mod a;
pub mod b;

pub type IntType = usize;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LandType {
    Ground,
    Tree,
}

impl UnsafeFrom<char> for LandType {
    fn ufrom(c: char) -> Self {
        match c {
            '.' => LandType::Ground,
            '#' => LandType::Tree,
            _ => panic!("Invalid character for LandType: {}", c),
        }
    }
}

struct Forest(Grid<LandType>);

impl FromStr for Forest {
    type Err = E;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(s.parse()?))
    }
}

impl Forest {
    fn count_squares(&self) -> IntType {
        self.0
            .iter_rows()
            .map(|row| {
                row.filter(|cs| *cs.val() == LandType::Tree)
                    .combinations(2)
                    .filter(|v| {
                        let offset = v[1].index.offset_from(v[0].index).transpose();
                        v[0].exists_and_matches(offset, Pointer::matches)
                            && v[1].exists_and_matches(offset, Pointer::matches)
                    })
                    .count()
            })
            .sum()
    }

    fn count_squares_rotated(&self) -> IntType {
        self.0
            .iter_flat()
            .filter(|cs| *cs.val() == LandType::Tree)
            .combinations(2)
            .filter(|v| {
                let offset = match v[1].index.offset_from(v[0].index) {
                    PositionOffset { x, y } if x < 0 || y <= 0 => return false,
                    PositionOffset { x, y } if x == 0 => PositionOffset::new(y, 0),
                    PositionOffset { x, y } => PositionOffset::new(0 - y, x),
                };
                v[0].exists_and_matches(offset, Pointer::matches)
                    && v[1].exists_and_matches(offset, Pointer::matches)
            })
            .count()
    }
}

#[cfg(test)]
mod test_a {
    use super::a::run;
    use util::read;

    #[test]
    fn sample() {
        assert_eq!(run(read("src/y26/d03/sample_a.txt").unwrap()).unwrap(), 30);
    }

    #[test]
    fn offical() {
        assert_eq!(run(read("src/y26/d03/input.txt").unwrap()).unwrap(), 331);
    }
}

#[cfg(test)]
mod test_b {
    use super::b::run;
    use util::read;

    #[test]
    fn sample() {
        assert_eq!(run(read("src/y26/d03/sample_b.txt").unwrap()).unwrap(), 196);
    }

    #[test]
    fn offical() {
        assert_eq!(run(read("src/y26/d03/input.txt").unwrap()).unwrap(), 1369);
    }
}
