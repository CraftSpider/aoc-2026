use std::collections::BTreeSet;
use std::fmt::Write;
use std::str::FromStr;

advent_of_code::solution!(5);

#[derive(Copy, Clone)]
enum Button<'a> {
    Append(u64),
    Mul(u64),
    Div(u64),
    Replace(&'a str, &'a str),
    Octal,
    Back,
}

impl Button<'_> {
    fn parse(input: &str) -> Vec<Button<'_>> {
        use chumsky::prelude::*;

        let int = text::int::<_, extra::Default>(10)
            .from_str::<u64>()
            .unwrapped();

        let parser = choice((
            just('*').ignore_then(int).map(|int| Button::Mul(int)),
            just('/').ignore_then(int).map(|int| Button::Div(int)),
            int.to_slice()
                .then(just("->").ignore_then(int.to_slice()))
                .map(|(val, rep)| Button::Replace(val, rep)),
            int.map(|val| Button::Append(val)),
            just("oct").map(|_| Button::Octal),
            just("bksp").map(|_| Button::Back),
        ))
        .delimited_by(just('['), just(']'))
        .padded()
        .repeated()
        .collect::<Vec<_>>();

        parser.parse(input).unwrap()
    }

    fn apply_to(&self, prev: u64) -> u64 {
        match self {
            Button::Append(val) => {
                if prev == 0 {
                    *val
                } else {
                    prev * 10 + *val
                }
            }
            Button::Mul(val) => prev * val,
            Button::Div(val) => prev / val,
            Button::Replace(old, new) => {
                let str = prev.to_string().replace(old, new);
                u64::from_str(&str).unwrap()
            }
            Button::Octal => {
                let mut out = String::new();
                write!(out, "{:o}", prev).unwrap();
                u64::from_str(&out).unwrap()
            }
            Button::Back => prev / 10,
        }
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let buttons = Button::parse(input);

    let mut vals = BTreeSet::from([0u64]);
    for _ in 0..3 {
        let mut new_vals = BTreeSet::new();
        for &val in &vals {
            for &button in &buttons {
                new_vals.insert(button.apply_to(val));
            }
        }
        vals.extend(new_vals);
    }

    Some(vals.iter().sum())
}

pub fn part_two(input: &str) -> Option<u64> {
    let buttons = Button::parse(input);

    let mut vals = BTreeSet::from([0u64]);

    loop {
        let mut new_vals = BTreeSet::new();
        for &val in &vals {
            for &button in &buttons {
                let new = button.apply_to(val);
                if new <= 9999 {
                    new_vals.insert(new);
                }
            }
        }
        let diff = new_vals.difference(&vals).count();
        if diff == 0 {
            break;
        }
        vals.extend(new_vals);
    }

    Some(vals.iter().sum())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(4268));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(35332647));
    }
}
