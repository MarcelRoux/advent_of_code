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
        .expect("Current colour not found in route");
    let target_index = COLOURS
        .iter()
        .position(|&c| c == target)
        .expect("Target colour not found in route.");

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

fn get_max_path_steps(route: &str) -> usize {
    /*
    This approach calculates the maximum steps by considering the theoretical maximum and subtracting a loss.

    This is achieved by grouping the colours together to maximize their contribution (6 steps each).
    Then arranging the groups in reverse order to minimizes the steps lost when transitioning between the different colours.

    These losses accumulate without overlap, so only the colour with the smallest nonzero index matters.
    The maximum is therefore the theoretical maximum minus the loss.

    "rybryb" becomes "rrbbyy" with a total of 32.
    since:
        r -> 0
        b -> 3
        y -> 2
    then
        y -> 2 is the smallest nonzero index, so the loss is 6 - 2 = 4.
    The theoretical maximum is distinct colours * observed distinct colours = 6 * 6 = 36
    Then factoring in the loss: the maximum steps are 36 - 4 = 32.

    This is equivalent to cycling through the colours where the optimization maximizes the steps between transitions.
    "rybryb" becomes "rrbbyy":
    since:
        r -> r = 6
        r -> r = 6
        r -> b = 4
        b -> b = 6
        b -> y = 4
        y -> y = 6
    Total = 6 + 6 + 4 + 6 + 4 + 6 = 32
    */
    let length = COLOURS.len();
    let mut count = 0;
    let mut min_index = length;

    for colour in route.chars() {
        let index = COLOURS
            .iter()
            .position(|&c| c == colour)
            .expect("Colour not found in route");

        count += 1;

        if index > 0 {
            min_index = min_index.min(index);
        }
    }

    let theoretical_max = count * length;
    let loss = length - min_index;

    let max_steps = theoretical_max - loss;

    max_steps
}

fn part_2(data: &Vec<String>) -> usize {
    let steps = get_max_path_steps(&data[0]);

    println!("Part 2");
    println!("Maximum steps: {:?}", steps);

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
    part_2(&data);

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

    #[test]
    fn test_get_max_path_steps() {
        let cases = [
            ("vrvbvg", 33),
            ("groovyyoyo", 55),
            ("roygbvroygbvroygbv", 103),
            ("v", 5),
            ("yb", 8),
            ("", 0),
            ("roygbvroyg", 55),
        ];

        for (route, expected) in cases {
            assert_eq!(get_max_path_steps(route), expected, "{route}");
        }
    }
}
