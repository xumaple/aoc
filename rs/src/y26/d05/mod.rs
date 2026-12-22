use util::*;

pub mod a;
pub mod b;

pub type IntType = u128;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Button {
    Number(IntType),
    Replace(IntType, IntType),
    Multiply(IntType),
    Divide(IntType),
    Backspace,
    Octal,
}

impl Button {
    fn apply_on(&self, n: IntType) -> IntType {
        match self {
            Self::Number(c) => {
                if n >= 1000 {
                    n
                } else {
                    n * 10 + *c
                }
            }
            Self::Replace(a, b) => format!("{n}")
                .replace(&format!("{a}"), &format!("{b}"))
                .uinto(),
            Self::Multiply(c) => {
                let new = n * *c;
                if new >= 10000 {
                    n
                } else {
                    new
                }
            }
            Self::Divide(c) => n / *c,
            Self::Backspace => n / 10,
            Self::Octal => {
                if n >= 4096 {
                    n
                } else {
                    format!("{n:o}").uinto()
                }
            }
        }
    }
}

impl FromStr for Button {
    type Err = E;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(match &s[1..str::len(s) - 1] {
            "oct" => Self::Octal,
            "bksp" => Self::Backspace,
            ss => match ss.len() {
                1 => Self::Number(ss.chars().nth(0).uinto()),
                2 => match ss.chars().nth(0).uinto() {
                    '*' => Self::Multiply(ss.chars().nth(1).uinto()),
                    '/' => Self::Divide(ss.chars().nth(1).uinto()),
                    _ => unreachable!(),
                },
                4 => Self::Replace(ss.chars().nth(0).uinto(), ss.chars().nth(3).uinto()),
                _ => unreachable!(),
            },
        })
    }
}

struct Microwave(Vec<Button>);

impl FromStr for Microwave {
    type Err = E;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(s.split_whitespace_parse().collect_vec()))
    }
}

#[cfg(test)]
mod test_a {
    use super::a::run;
    use util::read;

    #[test]
    fn sample() {
        assert_eq!(run(read("src/y26/d05/sample.txt").unwrap()).unwrap(), 4268);
    }

    #[test]
    fn offical() {
        assert_eq!(run(read("src/y26/d05/input.txt").unwrap()).unwrap(), 27409);
    }
}

#[cfg(test)]
mod test_b {
    use super::b::run;
    use util::read;

    #[test]
    fn sample() {
        assert_eq!(
            run(read("src/y26/d05/sample.txt").unwrap()).unwrap(),
            35332647
        );
    }

    #[test]
    fn offical() {
        assert_eq!(
            run(read("src/y26/d05/input.txt").unwrap()).unwrap(),
            40426197
        );
    }
}
