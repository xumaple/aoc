use super::error::E;
use super::UnsafeFrom;
use std::iter::Iterator;
use std::str::pattern::Pattern;
use std::string::ToString;

pub trait SmartString {
    fn ssplit_once<'a, P>(&'a self, delimiter: P) -> (&'a str, &'a str)
    where
        P: Pattern + ToString + Clone;

    fn before<'a, P>(&'a self, delimiter: P) -> &'a str
    where
        P: Pattern + ToString + Clone,
    {
        self.ssplit_once(delimiter).0
    }

    fn after<'a, P>(&'a self, delimiter: P) -> &'a str
    where
        P: Pattern + ToString + Clone,
    {
        self.ssplit_once(delimiter).1
    }

    fn split_parse<'a, 'func, T>(&'func self, delimiter: impl Pattern) -> impl Iterator<Item = T>
    where
        T: UnsafeFrom<&'a str>,
        'func: 'a;

    fn split_whitespace_parse<'a, 'func, T>(&'func self) -> impl Iterator<Item = T>
    where
        // Self: Sized,
        T: UnsafeFrom<&'a str>,
        'func: 'a;

    fn remove_whitespace<'a>(&'a self) -> String;

    fn rev(&self) -> String;

    fn indices<'a, P>(&'a self, pattern: P) -> impl Iterator<Item = usize>
    where
        P: Pattern;
}

impl<S> SmartString for S
where
    S: AsRef<str> + ?Sized,
{
    fn ssplit_once<'a, P>(&'a self, delimiter: P) -> (&'a str, &'a str)
    where
        P: Pattern + ToString + Clone,
    {
        self.as_ref()
            .split_once(delimiter.clone())
            .ok_or(E::SplitError(delimiter.to_string()))
            .unwrap()
    }

    fn split_parse<'a, 'func, T>(&'func self, delimiter: impl Pattern) -> impl Iterator<Item = T>
    where
        T: UnsafeFrom<&'a str>,
        'func: 'a,
    {
        self.as_ref().split(delimiter).map(T::ufrom)
    }

    fn split_whitespace_parse<'a, 'func, T>(&'func self) -> impl Iterator<Item = T>
    where
        // Self: Sized,
        T: UnsafeFrom<&'a str>,
        'func: 'a,
    {
        self.as_ref().trim().split_whitespace().map(T::ufrom)
    }

    fn remove_whitespace<'a>(&'a self) -> String {
        self.as_ref().replace(" ", "")
    }

    fn rev(&self) -> String {
        self.as_ref().chars().rev().collect::<String>()
    }

    fn indices<'a, P>(&'a self, pattern: P) -> impl Iterator<Item = usize>
    where
        P: Pattern,
    {
        self.as_ref().match_indices(pattern).map(|(idx, _)| idx)
    }
}

pub trait IntoString {
    fn into_string(&self) -> String;
}

impl IntoString for [u8] {
    fn into_string(&self) -> String {
        String::from_utf8_lossy(self).into_owned()
    }
}

#[cfg(test)]
mod smart_string_tests {
    use super::*;

    #[test]
    fn ssplit_once_ok() {
        assert_eq!("abcd".ssplit_once("bc"), ("a", "d"));
    }

    #[test]
    #[should_panic]
    fn ssplit_once_err() {
        let _ = "abcd".ssplit_once(":");
    }
}
