use aoc_2026::ScopeTimer;

// Map definitions.
const TREE: char = '#';
const _GROUND: char = '.';

#[derive(Clone, Copy)]
struct Coord {
    x: isize,
    y: isize,
}

impl Coord {
    /// Derives the other two corners of a square by rotating the
    /// vector from `self` to `other` by 90 degrees.
    fn rotated_square(self, other: Self) -> (Self, Self) {
        let dx = other.x - self.x;
        let dy = other.y - self.y;

        let c = Self {
            x: other.x - dy,
            y: other.y + dx,
        };

        let d = Self {
            x: self.x - dy,
            y: self.y + dx,
        };

        (c, d)
    }
}

struct Square {
    origin: Coord,
    side_length: usize,
}

/// Confirm if provided coordinates point to a square, provided 2 coordinates and a map.
///
/// Check if the coordinates are valid.
/// If not, return false.
///
/// If valid, check if a square is formed by the coordinates.
/// A square has all sides equal length with a tree at each corner.
fn is_square(map: &[Vec<char>], s: Square) -> bool {
    let (Ok(x), Ok(y), Ok(d)) = (
        usize::try_from(s.origin.x),
        usize::try_from(s.origin.y),
        usize::try_from(s.side_length),
    ) else {
        return false;
    };

    if d == 0 {
        return false;
    }

    let (Some(x2), Some(y2)) = (x.checked_add(d), y.checked_add(d)) else {
        return false;
    };

    let (Some(top), Some(bottom)) = (map.get(y), map.get(y2)) else {
        return false;
    };

    top.get(x) == Some(&TREE)
        && top.get(x2) == Some(&TREE)
        && bottom.get(x) == Some(&TREE)
        && bottom.get(x2) == Some(&TREE)
}

fn count_squares(map: &[Vec<char>]) -> usize {
    let height = map.len();
    let width = map[0].len();
    let mut count = 0;

    for s in 1..width.min(height) {
        for y in 0..height - s {
            for x in 0..width - s {
                if is_square(
                    map,
                    Square {
                        origin: Coord {
                            x: x.try_into().expect("x exceeds isize"),
                            y: y.try_into().expect("y exceeds isize"),
                        },
                        side_length: s,
                    },
                ) {
                    count += 1;
                }
            }
        }
    }

    count
}

fn parse_input(input: &str) -> Vec<Vec<char>> {
    input.lines().map(|line| line.chars().collect()).collect()
}

fn load_input(path: &str) -> Result<Vec<Vec<char>>, Box<dyn std::error::Error>> {
    let input = std::fs::read_to_string(path)?;
    let data = parse_input(&input);

    println!(
        "Data len and sample: {:?}, {:?}",
        data.len(),
        data.get(0..3)
    );

    Ok(data)
}

fn part_01(map: &[Vec<char>]) {
    let _timer = ScopeTimer::new("Part 01");
    println!("Part 01: {}", count_squares(map));
}

fn is_tree(map: &[Vec<char>], coord: Coord) -> bool {
    let (Ok(x), Ok(y)) = (usize::try_from(coord.x), usize::try_from(coord.y)) else {
        return false;
    };

    map.get(y).and_then(|row| row.get(x)) == Some(&TREE)
}

/// Counts all squares, including rotated ones, using pairs of trees
/// as adjacent corners to derive the remaining two corners.
///
/// Each square is discovered four times, once per directed side.
fn count_rotated_squares(map: &[Vec<char>]) -> usize {
    // Collect tree coordinates to avoid checking empty cells.
    let trees: Vec<Coord> = map
        .iter()
        .enumerate()
        .flat_map(|(y, row)| {
            row.iter().enumerate().filter_map(move |(x, &cell)| {
                (cell == TREE).then_some(Coord {
                    x: x as isize,
                    y: y as isize,
                })
            })
        })
        .collect();

    let mut count = 0;

    // Treat each ordered pair as one side of a potential square.
    for &a in &trees {
        for &b in &trees {
            if a.x == b.x && a.y == b.y {
                continue;
            }

            // Rotate the side vector 90° to derive the other corners.
            let (c, d) = a.rotated_square(b);

            if is_tree(map, c) && is_tree(map, d) {
                count += 1;
            }
        }
    }

    // Each square was counted once per side.
    count / 4
}

fn part_02(map: &[Vec<char>]) {
    let _timer = ScopeTimer::new("Part 02");
    println!("Part 01: {}", count_rotated_squares(map));
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| concat!(env!("CARGO_MANIFEST_DIR"), "/../inputs/day03.txt").into());

    println!("Loading input: {:?}", path);

    let map = load_input(&path)?;

    part_01(&map);
    part_02(&map);

    Ok(())
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn test_one_square() {
        let cases = [
            "#...#
.....
.....
.....
#...#",
            ".#..#
.....
.....
.#..#
.....",
            ".....
.....
.##..
.##..
.....",
            "#.###
.##.#
##.##
.#.#.
.##.#",
        ];

        for input in cases {
            let map = parse_input(&input);
            assert_eq!(count_squares(&map), 1);
        }
    }

    #[test]
    fn test_two_squares() {
        let cases = [
            "#..#
.##.
.##.
#..#",
            "#...#
.....
..#.#
.....
#.#.#",
            "#...#..
.......
..#...#
.......
#...#..
.......
..#...#",
            ".##..
.##.#
.....
#.##.
..##.",
        ];

        for input in cases {
            let map = parse_input(&input);
            assert_eq!(count_squares(&map), 2);
        }
    }

    #[test]
    fn test_five_squares() {
        let case = "#.#.#
.....
#.#.#
.....
#.#.#";
        let map = parse_input(&case);
        assert_eq!(count_squares(&map), 5);
    }

    #[test]
    fn test_thirty_squares() {
        let case = "#####
#####
#####
#####
#####";
        let map = parse_input(&case);
        assert_eq!(count_squares(&map), 30);
    }

    #[test]
    fn test_part2_one_square() {
        let cases = [
            "#...#
.....
.....
.....
#...#",
            "
.#...
....#
.....
#....
...#.",
            "
..#..
.....
#...#
.....
..#..",
            "....#..
.......
#......
.......
......#
.......
..#....",
        ];

        for input in cases {
            let map = parse_input(&input);
            assert_eq!(count_rotated_squares(&map), 1);
        }
    }
}
