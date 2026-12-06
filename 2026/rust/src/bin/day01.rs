use std::collections::HashMap;
use std::hash::Hash;

fn load_input<T>(path: &str) -> Result<Vec<T>, Box<dyn std::error::Error>>
where
    T: std::str::FromStr + std::fmt::Debug,
    T::Err: std::error::Error + 'static,
{
    let input = std::fs::read_to_string(path)?;
    let data: Vec<T> = input
        .lines()
        .map(str::parse::<T>)
        .collect::<Result<_, _>>()?;

    println!(
        "Data len and sample: {:?}, {:?}",
        data.len(),
        data.get(0..3)
    );

    Ok(data)
}

fn most_common<T>(items: &Vec<T>, n: usize) -> Vec<(&T, usize)>
where
    T: Eq + Hash,
{
    let mut counts = HashMap::new();

    for item in items {
        *counts.entry(item).or_insert(0) += 1;
    }

    let mut counts_vec: Vec<(&T, usize)> = counts.into_iter().collect();
    counts_vec.sort_by_key(|a| std::cmp::Reverse(a.1));

    counts_vec.into_iter().take(n).collect()
}

fn least_common<T>(items: &Vec<T>, n: usize) -> Vec<(&T, usize)>
where
    T: Eq + Hash,
{
    let mut counts = HashMap::new();

    for item in items {
        *counts.entry(item).or_insert(0) += 1;
    }

    let mut counts_vec: Vec<(&T, usize)> = counts.into_iter().collect();
    counts_vec.sort_by_key(|a| a.1);

    counts_vec.into_iter().take(n).collect()
}

fn part_1(data: &Vec<i32>) -> i32 {
    let most_common_3 = most_common(data, 3);
    let res = most_common_3.iter().map(|(item, _)| *item).product::<i32>();

    println!("Part 1");
    println!("Most common 3: {:?}", most_common_3);
    println!("Multiple of most common 3: {:?}", res);

    res
}

fn part_2(data: &Vec<i32>) -> i32 {
    let least_common_3 = least_common(data, 3);
    let res = least_common_3
        .iter()
        .map(|(item, _)| *item)
        .product::<i32>();

    println!("Part 2");
    println!("Least common 3: {:?}", least_common_3);
    println!("Multiple of least common 3: {:?}", res);

    res
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args().nth(1).unwrap_or_else(|| {
        concat!(env!("CARGO_MANIFEST_DIR"), "../inputs/day01.sample.txt").into()
    });
    println!("Loading input: {:?}", path);

    let data = load_input::<i32>(&path)?;

    let _result_1 = part_1(&data);
    let _result_2 = part_2(&data);

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_most_common() {
        let data = vec![1, 2, 2, 3, 3, 3];
        let result = most_common(&data, 2);
        assert_eq!(result, vec![(&3, 3), (&2, 2)]);
    }

    #[test]
    fn test_least_common() {
        let data = vec![1, 2, 2, 3, 3, 3];
        let result = least_common(&data, 2);
        assert_eq!(result, vec![(&1, 1), (&2, 2)]);
    }

    #[test]
    fn test_load_input() {
        let path = "tests/test_input.txt";
        let result = load_input::<i32>(path).unwrap();
        assert_eq!(result, vec![1, 2, 3, 4, 5]);
    }

    #[test]
    fn test_part_1() {
        let data = vec![1, 2, 2, 3, 3, 3, 4, 4, 4, 4];
        let result = part_1(&data);
        assert_eq!(result, 4 * 3 * 2);
    }

    #[test]
    fn test_part_2() {
        let data = vec![1, 2, 2, 3, 3, 3, 4, 4, 4, 4];
        let result = part_2(&data);
        // 1 * 2 * 3, with 1 removed due to clippy.
        assert_eq!(result, 2 * 3);
    }
}
