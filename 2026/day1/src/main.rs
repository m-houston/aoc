extern crate core;

fn main() {
    // Read input
    let test = include_str!("../test.txt");
    let input = include_str!("../input.txt");

    println!("Part 1 test: {}", part1(test));
    println!("Part 1 full: {}", part1(input));

    println!("Part 2 full: {}", part2(input));
}

fn part1(input: &str) -> i32 {
    let mut counts = to_counts(input);

    // Sort pairs by count descending
    counts.sort_by(|v1, v2| v2.1.cmp(&v1.1));

    // Select 3 most frequent numbers
    let top3 = counts.iter().take(3).map(|x| x.0).collect::<Vec<i32>>();

    // Multiply numbers to calculate answer
    let result= top3.iter().product();

    result
}

fn part2(input: &str) -> i32 {
    let mut counts = to_counts(input);

    // Sort pairs by count descending
    counts.sort_by(|v1, v2| v1.1.cmp(&v2.1));

    // Select 3 least frequent numbers
    let top3 = counts.iter().take(3).map(|x| x.0).collect::<Vec<i32>>();

    // Multiply numbers to calculate answer
    let result= top3.iter().product();

    result
}

fn to_counts(input: &str) -> Vec<(i32, i32)> {
    // Parse lines to ints
    let lines = input.lines();
    let mut numbers = lines.map(|line| line.parse::<i32>().unwrap()).collect::<Vec<i32>>();

    // Sort
    numbers.sort();

    // Collect count of each number
    let mut counts: Vec::<(i32, i32)> = Vec::new();
    let mut current_value = -1;
    let mut count = 0;

    numbers.iter().for_each(|&n| {
        if current_value != n {
            if count > 0 {
                counts.append(&mut vec![(current_value, count)]);
            }
            count = 0;
        }
        current_value = n;
        count += 1;
    });

    if count > 0 {
        counts.append(&mut vec![(current_value, count)]);
    }
    counts
}
