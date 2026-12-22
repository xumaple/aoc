use util::*;

pub mod a;
pub mod b;

pub type IntType = u128;

#[cfg(test)]
mod test_a {
    use super::a::run;
    use util::read;

    #[test]
    fn sample() {
        assert_eq!(
            run(read("src/y26/d01/sample.txt").unwrap()).unwrap(),
            186276
        );
    }

    #[test]
    fn offical() {
        assert_eq!(
            run(read("src/y26/d01/input.txt").unwrap()).unwrap(),
            609261609
        );
    }
}

#[cfg(test)]
mod test_b {
    use super::b::run;
    use util::read;

    #[test]
    fn sample() {
        assert_eq!(
            run(read("src/y26/d01/sample.txt").unwrap()).unwrap(),
            193050
        );
    }

    #[test]
    fn offical() {
        assert_eq!(
            run(read("src/y26/d01/input.txt").unwrap()).unwrap(),
            136550880
        );
    }
}
