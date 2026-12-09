use std::cmp::Reverse;
use std::str::FromStr;

advent_of_code::solution!(1);

pub fn part_one(input: &str) -> Option<u64> {
    let mut ids = input
        .lines()
        .map(u64::from_str)
        .map(Result::unwrap)
        .collect::<Vec<_>>();
    ids.sort();
    let mut out = ids.into_iter().fold(Vec::new(), |mut vec, id| {
        match vec.last_mut() {
            Some((lid, num)) if *lid == id => *num += 1,
            _ => vec.push((id, 1)),
        }
        vec
    });

    out.sort_by_key(|(_, count)| Reverse(*count));

    Some(out[0].0 * out[1].0 * out[2].0)
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut ids = input
        .lines()
        .map(u64::from_str)
        .map(Result::unwrap)
        .collect::<Vec<_>>();
    ids.sort();
    let mut out = ids.into_iter().fold(Vec::new(), |mut vec, id| {
        match vec.last_mut() {
            Some((lid, num)) if *lid == id => *num += 1,
            _ => vec.push((id, 1)),
        }
        vec
    });

    out.sort_by_key(|(_, count)| *count);

    Some(out[0].0 * out[1].0 * out[2].0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
