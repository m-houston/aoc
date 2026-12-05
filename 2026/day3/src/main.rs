use std::cmp::max;

type Grid = Vec<Vec<char>>;

fn main() {
    // Read input
    let mut input = include_str!("../input.txt").trim().lines();
    let mut map = Grid::new();
    while let Some(line) = input.next() {
        let row: Vec<char> = line.chars().collect();
        map.push(row);
    }

    let squares = count_squares(&map);
    println!("Squares: {}", squares);
}

fn count_squares(map: &Grid) -> i32 {
    let mut count = 0;
    let Some(first_row) = map.first() else {
        return 0;
    };

    let height = map.len();
    let width = first_row.len();

    for size in 1..height.min(width) {
        for y in 0..height - size {
            for x in 0..width - size {
                let corners = [
                    map[y][x],
                    map[y][x + size],
                    map[y + size][x],
                    map[y + size][x + size],
                ];
                if corners == ['#'; 4] {
                    count += 1;
                }
            }
        }
    }

    count
}

#[cfg(test)]
mod test {
    use crate::{Grid, count_squares};
    use std::str::FromStr;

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
    fn test() {
        let mut example_lines = include_str!("../examples.txt").lines();

        while let Some(testcase) = example_lines.next() {
            // Parse test case
            // TODO better parsing
            let mut parts = testcase.split(":").take(2).map(i32::from_str);
            let size = parts.next().unwrap().unwrap();
            let expected_squares = parts.next().unwrap().unwrap();
            println!("Size: {}, Expected squares: {}", size, expected_squares);

            // Read map
            let mut map = Grid::new();
            for i in 0..size {
                let row: Vec<char> = example_lines.next().unwrap().chars().collect();
                map.push(row);
            }
            println!("{}", format(&map));

            // Count squares
            let squares = count_squares(&map);
            assert_eq!(squares, expected_squares);
        }
    }
}
