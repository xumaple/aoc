use util::*;

pub mod a;
pub mod b;

pub type IntType = usize;

enum Color {
    Known(char),
    Wild,
}

impl UnsafeFrom<char> for Color {
    fn ufrom(c: char) -> Self {
        match c {
            'r' | 'o' | 'y' | 'g' | 'b' | 'v' => Color::Known(c),
            _ => Color::Wild,
        }
    }
}

struct BarCode(Vec<Color>);

impl<I: Iterator<Item = char>> From<I> for BarCode {
    fn from(iter: I) -> Self {
        BarCode(iter.map(Color::ufrom).collect())
    }
}

impl BarCode {
    fn shortest_possible_sequence(&self) -> usize {
        (1..self.0.len())
            .find(|&length| self.possible_sequence_length(length))
            .unwrap_or(self.0.len())
    }

    fn possible_sequence_length(&self, length: usize) -> bool {
        for i in 0..length {
            let mut seen = None;
            for j in (i..self.0.len()).step_by(length) {
                match self.0[j] {
                    Color::Known(c) => {
                        if let Some(seen_c) = seen {
                            if seen_c != c {
                                return false;
                            }
                        } else {
                            seen = Some(c);
                        }
                    }
                    Color::Wild => {}
                }
            }
        }
        true
    }
}

#[cfg(test)]
mod test_a {
    use super::a::run;
    use util::read;

    #[test]
    fn sample() {
        assert_eq!(run(read("src/y26/d04/sample.txt").unwrap()).unwrap(), 16);
    }

    #[test]
    fn offical() {
        assert_eq!(run(read("src/y26/d04/input.txt").unwrap()).unwrap(), 7835);
    }
}

#[cfg(test)]
mod test_b {
    use super::b::run;
    use util::read;

    #[test]
    fn sample() {
        assert_eq!(run(read("src/y26/d04/sample.txt").unwrap()).unwrap(), 29);
    }

    #[test]
    fn offical() {
        assert_eq!(run(read("src/y26/d04/input.txt").unwrap()).unwrap(), 1832);
    }
}
