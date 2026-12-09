use std::ops::Index;

advent_of_code::solution!(3);

#[derive(Debug)]
struct Map {
    width: usize,
    trees: Vec<bool>,
}

impl Map {
    fn parse(input: &str) -> Map {
        let width = input.lines().next().unwrap().len();
        let trees = input
            .chars()
            .filter_map(|c| match c {
                '.' => Some(false),
                '#' => Some(true),
                _ => None,
            })
            .collect::<Vec<_>>();
        Map { width, trees }
    }

    fn width(&self) -> usize {
        self.width
    }

    fn height(&self) -> usize {
        self.trees.len() / self.width
    }

    fn get(&self, x: usize, y: usize) -> Option<bool> {
        if x >= self.width {
            return None;
        }
        self.trees.get(x + y * self.width).copied()
    }

    fn find_square(&self, x: usize, y: usize, size: usize) -> Option<bool> {
        let tl = self.get(x, y)?;
        let tr = self.get(x + size, y)?;
        let bl = self.get(x, y + size)?;
        let br = self.get(x + size, y + size)?;
        Some(tl && tr && bl && br)
    }

    fn find_square_diag(&self, x1: usize, y1: usize, x2: usize, y2: usize) -> Option<bool> {
        let dx = x2 - x1;
        let dy = y2 - y1;

        // We assume x1,y1 is a tree already
        let tr = self.get(x2, y2)?;
        let br = self.get(x1.checked_sub(dy)?, y1 + dx)?;
        let bl = self.get(x2.checked_sub(dy)?, y2 + dx)?;
        Some(tr && br && bl)
    }
}

impl Index<(usize, usize)> for Map {
    type Output = bool;

    fn index(&self, (x, y): (usize, usize)) -> &Self::Output {
        if x >= self.width {
            panic!();
        }
        &self.trees[x + y * self.width]
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let m = Map::parse(input);

    let mut squares = 0;
    for i in 0..m.width() - 1 {
        for j in 0..m.height() - 1 {
            for size in 1..m.width() - i {
                match m.find_square(i, j, size) {
                    Some(true) => squares += 1,
                    Some(false) => (),
                    None => break,
                }
            }
        }
    }
    Some(squares)
}

pub fn part_two(input: &str) -> Option<u64> {
    let m = Map::parse(input);

    let mut squares = 0;
    for i in 0..m.width() - 1 {
        for j in 0..m.height() - 1 {
            // Yikes: We need to check all squares right and down from this one, and any trees we save
            //        the vector. Then we check the remaining two corners based on that vector.
            if m.get(i, j).is_none_or(|t| !t) {
                continue;
            }

            for i2 in i + 1..m.width() {
                for j2 in j..m.height() {
                    match m.find_square_diag(i, j, i2, j2) {
                        Some(true) => squares += 1,
                        Some(false) | None => (),
                    }
                }
            }
        }
    }
    Some(squares)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 1,
        ));
        assert_eq!(result, Some(1));

        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 2,
        ));
        assert_eq!(result, Some(2));

        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 3,
        ));
        assert_eq!(result, Some(5));

        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 4,
        ));
        assert_eq!(result, Some(30));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 1,
        ));
        assert_eq!(result, Some(5));

        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 5,
        ));
        assert_eq!(result, Some(1));

        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 6,
        ));
        assert_eq!(result, Some(1));

        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 7,
        ));
        assert_eq!(result, Some(1));

        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 8,
        ));
        assert_eq!(result, Some(1));

        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 9,
        ));
        assert_eq!(result, Some(6));

        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 10,
        ));
        assert_eq!(result, Some(6));

        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 11,
        ));
        assert_eq!(result, Some(196));
    }
}
