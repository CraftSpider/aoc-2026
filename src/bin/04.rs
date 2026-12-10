advent_of_code::solution!(4);

fn find_pattern(input: &[u8]) -> Vec<u8> {
    // eprintln!("Testing {input:?}");

    for i in 1..=input.len() {
        let mut result = vec![None; i];

        let overlap = input.chunks(i).try_for_each(|chunk| {
            for (idx, val) in chunk.iter().enumerate() {
                if *val == b'?' {
                    continue;
                }
                match result[idx] {
                    None => result[idx] = Some(*val),
                    Some(prev) if prev != *val => return None,
                    _ => (),
                }
            }
            Some(())
        });

        // eprintln!("  Result {i}: {result:?}");

        if overlap.is_some() {
            return result.into_iter().map(|val| val.unwrap_or(b'r')).collect();
        }
    }
    unreachable!()
}

pub fn part_one(input: &str) -> Option<u64> {
    // Cut input into slices of length N and overlap them all
    // The smallest overlap with no duplicates is our answer, with unknowns filled with a random value

    let mut count = 0;
    for line in input.lines() {
        count += find_pattern(line.as_bytes()).len() as u64;
    }
    Some(count)
}

pub fn part_two(input: &str) -> Option<u64> {
    let input = input.replace("\n", "");
    Some(find_pattern(input.as_bytes()).len() as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file_part(
            "examples", DAY, 1,
        ));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file_part(
            "examples", DAY, 2,
        ));
        assert_eq!(result, Some(16));
    }
}
