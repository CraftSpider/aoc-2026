advent_of_code::solution!(2);

#[repr(u8)]
#[derive(Copy, Clone, Debug, PartialEq, PartialOrd)]
enum Waypoint {
    R,
    O,
    Y,
    G,
    B,
    V,
}

impl Waypoint {
    fn from_char(c: char) -> Option<Waypoint> {
        Some(match c.to_ascii_uppercase() {
            'R' => Waypoint::R,
            'O' => Waypoint::O,
            'Y' => Waypoint::Y,
            'G' => Waypoint::G,
            'B' => Waypoint::B,
            'V' => Waypoint::V,
            _ => return None,
        })
    }

    fn as_i8(self) -> i8 {
        self as u8 as i8
    }

    fn mod_dist(self, other: Waypoint) -> u64 {
        if self == other {
            return 6;
        }
        let diff = other.as_i8() - self.as_i8();
        diff.rem_euclid(6) as u64
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    Some(
        input
            .trim()
            .chars()
            .map(Waypoint::from_char)
            .map(Option::unwrap)
            .fold((Waypoint::R, 0), |(cur, steps), next| {
                (next, steps + cur.mod_dist(next))
            })
            .1,
    )
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut instrs = input
        .trim()
        .chars()
        .map(Waypoint::from_char)
        .map(Option::unwrap)
        .collect::<Vec<_>>();

    instrs.sort_by_key(|w| match w {
        Waypoint::R => 0,
        Waypoint::V => 1,
        Waypoint::B => 2,
        Waypoint::G => 3,
        Waypoint::Y => 4,
        Waypoint::O => 5,
    });

    Some(
        instrs
            .into_iter()
            .fold((Waypoint::R, 0), |(cur, steps), next| {
                (next, steps + cur.mod_dist(next))
            })
            .1,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 1,
        ));
        assert_eq!(result, Some(11));

        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 2,
        ));
        assert_eq!(result, Some(30));

        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 3,
        ));
        assert_eq!(result, Some(35));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 4,
        ));
        assert_eq!(result, Some(32));

        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 5,
        ));
        assert_eq!(result, Some(33));

        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 6,
        ));
        assert_eq!(result, Some(55));

        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 7,
        ));
        assert_eq!(result, Some(103));
    }
}
