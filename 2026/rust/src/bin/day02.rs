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

const COLOURS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

// char implements Copy so no dereferencing is required.
fn get_step_count(current: char, target: char) -> usize {
    let current_index = COLOURS
        .iter()
        .position(|&c| c == current)
        .expect("Current color not found in route");
    let target_index = COLOURS
        .iter()
        .position(|&c| c == target)
        .expect("Target color not found in route.");

    // Ensure no unsigned integer underflow.
    let length = COLOURS.len();
    let steps = (target_index + length - current_index - 1) % length + 1;

    steps
}

fn get_path_steps(route: &str) -> usize {
    let mut current = 'r';
    let mut steps = 0;

    for target in route.chars() {
        steps += get_step_count(current, target);
        current = target;
    }

    steps
}

fn part_1(data: &Vec<String>) -> usize {
    let steps = get_path_steps(&data[0]);

    println!("Part 1");
    println!("Total steps: {:?}", steps);

    steps
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    print!("Hello, world!");

    let path = std::env::args().nth(1).unwrap_or_else(|| {
        concat!(env!("CARGO_MANIFEST_DIR"), "../inputs/day01.sample.txt").into()
    });
    println!("Loading input: {:?}", path);

    let data = load_input::<String>(&path)?;

    for (i, line) in data.iter().enumerate() {
        println!("Line {}: {:?}", i, line);
    }

    part_1(&data);

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_step_count() {
        let cases = [
            ('r', 'r', 6),
            ('r', 'o', 1),
            ('r', 'y', 2),
            ('r', 'g', 3),
            ('r', 'b', 4),
            ('r', 'v', 5),
            ('o', 'r', 5),
            ('o', 'o', 6),
            ('o', 'y', 1),
            ('o', 'g', 2),
            ('o', 'b', 3),
            ('o', 'v', 4),
            ('y', 'r', 4),
            ('y', 'o', 5),
            ('y', 'y', 6),
            ('y', 'g', 1),
            ('y', 'b', 2),
            ('y', 'v', 3),
            ('g', 'r', 3),
            ('g', 'o', 4),
            ('g', 'y', 5),
            ('g', 'g', 6),
            ('g', 'b', 1),
            ('g', 'v', 2),
            ('b', 'r', 2),
            ('b', 'o', 3),
            ('b', 'y', 4),
            ('b', 'g', 5),
            ('b', 'b', 6),
            ('b', 'v', 1),
            ('v', 'r', 1),
            ('v', 'o', 2),
            ('v', 'y', 3),
            ('v', 'g', 4),
            ('v', 'b', 5),
            ('v', 'v', 6),
        ];

        for (current, target, expected) in cases {
            assert_eq!(
                get_step_count(current, target),
                expected,
                "{current} -> {target}"
            );
        }
    }

    #[test]
    fn test_get_path_steps() {
        let route = "obbvb";
        let steps = get_path_steps(route);
        assert_eq!(steps, 16);

        let route = "roygbv";
        let steps = get_path_steps(route);
        assert_eq!(steps, 11);

        let route = "vbgyor";
        let steps = get_path_steps(route);
        assert_eq!(steps, 30);

        let route = "vvvvvv";
        let steps = get_path_steps(route);
        assert_eq!(steps, 35);

        let route = "rrrooyyggbbvv";
        let steps = get_path_steps(route);
        assert_eq!(steps, 53);
    }
}
