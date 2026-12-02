use std::collections::HashMap;

pub fn part1(input: &[String]) -> usize {
    let parsed = parse(input);
    sum_differences(&parsed)
}

pub fn part2(input: &[String]) -> usize {
    let mut parsed = parse2(input);
    maximize_length(&mut parsed)
}

fn maximize_length(id_counts: &mut HashMap<usize, usize>) -> usize {
    let mut total = 0;
    let mut current = 0;
    while !id_counts.is_empty() {
        let possibilities = number_to_sorted_best(current);
        for i in possibilities {
            if let Some(count) = id_counts.get_mut(&i) {
                *count -= 1;
                if *count == 0 {
                    id_counts.remove(&i);
                }
                total+=calculate_difference(current, i);
                current = i;
                break;
            }
        }
    }
    total
}

fn sum_differences(input: &Vec<usize>) -> usize {
    let mut start = 0;
    let mut total = 0;
    for end in input {
        total += calculate_difference(start, *end);
        start = *end
    }
    total
}

fn calculate_difference(start:usize, end:usize) -> usize {
    if start == end {
        return 6
    } else if start > end {
        return 6 - (start - end)
    }
    start.abs_diff(end)
}

fn color_to_number(c:char) -> usize {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => unreachable!()
    }
}

fn number_to_sorted_best(n:usize) -> Vec<usize> {
    match n {
        0 => vec![0,5,4,3,2,1],
        1 => vec![1,0,5,4,3,2],
        2 => vec![2,1,0,5,4,3],
        3 => vec![3,2,1,0,5,4],
        4 => vec![4,3,2,1,0,5],
        5 => vec![5,4,3,2,1,0],
        _ => unreachable!()
    }
}

fn parse(strings: &[String]) -> Vec<usize> {
    strings.first().unwrap().chars().map(|x|color_to_number(x)).collect()
}

fn parse2(strings: &[String]) -> HashMap<usize,usize> {
    let mut color_counts: HashMap<usize, usize> = HashMap::new();
    for c in strings.first().unwrap().chars() {
        *color_counts.entry(color_to_number(c)).or_insert(0) += 1
    }
    color_counts
}

#[cfg(test)]
mod tests {
    use super::*;

    fn get_input1() -> Vec<String> {
        "roygbv".lines().map(|s| String::from(s.trim())).collect()
    }
    fn get_input2() -> Vec<String> {
        "vbgyor".lines().map(|s| String::from(s.trim())).collect()
    }
    fn get_input3() -> Vec<String> {
        "vvvvvv".lines().map(|s| String::from(s.trim())).collect()
    }
    fn get_input2_1() -> Vec<String> {
        "rybryb".lines().map(|s| String::from(s.trim())).collect()
    }

    #[test]
    fn test_1_distance1() {
        assert_eq!(1, calculate_difference(color_to_number('r'),color_to_number('o')));
    }

    #[test]
    fn test_1_distance2() {
        assert_eq!(3, calculate_difference(color_to_number('o'),color_to_number('b')));
    }

    #[test]
    fn test_1_distance3() {
        assert_eq!(6, calculate_difference(color_to_number('b'),color_to_number('b')));
    }
    
    #[test]
    fn test_1_distance4() {
        assert_eq!(1, calculate_difference(color_to_number('b'),color_to_number('v')));
    }

    #[test]
    fn test_1_distance5() {
        assert_eq!(5, calculate_difference(color_to_number('v'),color_to_number('b')));
    }

    #[test]
    fn test_part1_1() {
        assert_eq!(11, part1(&get_input1()));
    }

    #[test]
    fn test_part1_2() {
        assert_eq!(30, part1(&get_input2()));
    }

    #[test]
    fn test_part1_3() {
        assert_eq!(35, part1(&get_input3()));
    }

    #[test]
    fn test_part2_1() {
        assert_eq!(32, part2(&get_input2_1()));
    }
}
