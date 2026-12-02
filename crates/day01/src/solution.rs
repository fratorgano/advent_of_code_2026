use std::collections::HashMap;

pub fn part1(input: &[String]) -> usize {
    let parsed = parse(input);
    multiply_three_most_least_common_ids(&parsed, true)
}

pub fn part2(input: &[String]) -> usize {
    let parsed = parse(input);
    multiply_three_most_least_common_ids(&parsed, false)
}

fn multiply_three_most_least_common_ids(ids: &[usize], most_common: bool) -> usize {
    let mut id_counts: HashMap<usize, usize> = HashMap::new();

    for &id in ids {
        *id_counts.entry(id).or_default() += 1;
    }
    // println!("{:?}", id_counts);
    let mut values: Vec<(&usize, &usize)> = id_counts.iter().collect();
    if most_common {
        values.sort_by(|a, b| b.1.cmp(a.1));
    } else {
        values.sort_by(|a, b| a.1.cmp(b.1));
    }

    // println!("Sorted: {:?}", values);

    values
        .iter()
        .take(3)
        .map(|(id, _)| id)
        .fold(1, |acc, x| *x * acc)
}

fn parse(strings: &[String]) -> Vec<usize> {
    let mut vec = Vec::new();
    for line in strings {
        let value = line.parse().unwrap();
        vec.push(value);
    }
    vec
}

#[cfg(test)]
mod tests {
    use super::*;

    fn get_input() -> Vec<String> {
        "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76"
        .lines()
        .map(|s| String::from(s.trim()))
        .collect()
    }

    #[test]
    fn test_part1() {
        assert_eq!(186276, part1(&get_input()));
    }

    #[test]
    fn test_part2() {
        assert_eq!(193050, part2(&get_input()));
    }
}
