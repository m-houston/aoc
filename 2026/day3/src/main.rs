type Grid = Vec<Vec<char>>;

fn main() {
    // Read input
    let input = include_str!("../input.txt").trim().lines();
    let map = parse_grid(input);

    let squares_part1 = count_squares(&map, false);
    println!("Part 1 squares: {}", squares_part1);

    let squares_part2 = count_squares(&map, true);
    println!("Part 2 squares: {}", squares_part2);
}

fn parse_grid<'a>(rows: impl IntoIterator<Item = &'a str>) -> Grid {
    rows.into_iter().map(|row| row.chars().collect()).collect()
}

fn count_squares(map: &Grid, rotations: bool) -> i32 {
    let mut count = 0;
    let Some(first_row) = map.first() else {
        return 0;
    };

    let height = map.len();
    let width = first_row.len();

    for stride in 1..height.min(width) {
        for y in 0..height - stride {
            for x in 0..width - stride {
                let max_offset = if rotations { stride } else { 1 };
                for offset in 0..max_offset {
                    let corners = [
                        map[y][x + offset],
                        map[y + offset][x + stride],
                        map[y + stride - offset][x],
                        map[y + stride][x + stride - offset],
                    ];
                    if corners == ['#'; 4] {
                        count += 1;
                    }
                }
            }
        }
    }

    count
}

#[cfg(test)]
mod test {
    use crate::{Grid, count_squares, parse_grid};

    fn format(grid: &Grid) -> String {
        let mut res = String::new();
        grid.iter().for_each(|line| {
            line.iter().for_each(|c| {
                res.push(*c);
                res.push(' ')
            });
            res.push('\n');
        });
        res
    }

    #[test]
    fn test_part1() {
        let mut example_lines = include_str!("../examples.txt").lines();

        while let Some((size, expected)) = example_lines.next().map(parse_testcase) {
            println!("Size: {}, Expected squares: {}", size, expected);

            // Read map
            let map = parse_grid(example_lines.by_ref().take(size));
            println!("{}", format(&map));

            // Count squares
            let squares = count_squares(&map, false);
            assert_eq!(squares, expected);
        }
    }

    #[test]
    fn test_part2() {
        let mut example_lines = include_str!("../examples2.txt").lines();

        while let Some((size, expected)) = example_lines.next().map(parse_testcase) {
            println!("Size: {}, Expected squares: {}", size, expected);

            // Read map
            let map = parse_grid(example_lines.by_ref().take(size));
            println!("{}", format(&map));

            // Count squares
            let squares = count_squares(&map, true);
            assert_eq!(squares, expected);
        }
    }

    fn parse_testcase(testcase: &str) -> (usize, i32) {
        let Some((Ok(size), Ok(expected))) = testcase
            .split_once(":")
            .map(|(a, b)| (a.parse::<usize>(), b.parse::<i32>()))
        else {
            panic!("Invalid testcase: {}", testcase);
        };
        (size, expected)
    }
}
