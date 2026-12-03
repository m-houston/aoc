fn main() {
    // Read input
    let test = "obbvb";
    let input = include_str!("../input.txt").trim();
    let program: Vec<char> = input.chars().collect();
    let test_program: Vec<char> = test.chars().collect();

    println!("Part 1 Test: {}", distance(&test_program));
    println!("Part 1 Input: {}", distance(&program));

    testpart2("rrbbyy", 32);
    testpart2("vrvbvg", 33);
    testpart2("groovyyoyo", 55);
    testpart2("roygbvroygbvroygbv", 103);

    let max_program = sort_max_distance(&program);
    println!("Part 2 Input: {}", distance(&max_program));
}

fn testpart2(test: &str, expected: i32) {
    let program: Vec<char> = test.chars().collect();
    let max_program = sort_max_distance(&program);
    let distance = distance(&max_program);
    println!(
        "Part 2 test: {} = {} MATCH?: {}",
        test,
        distance,
        distance == expected
    );
}

fn sort_max_distance(program: &[char]) -> Vec<char> {
    let mut max_program: Vec<char> = program.to_vec();

    max_program.sort_unstable_by_key(|&color| preferred_order(color));

    max_program
}

fn distance(program: &[char]) -> i32 {
    let mut total: i32 = 0;
    let mut current_waypoint = colour_index('r');

    for p in program.iter().copied().map(colour_index) {
        let d = distance_between(current_waypoint, p);
        // println!("{} -> {} = {}", current_waypoint, p, d);
        total += d;
        current_waypoint = p;
    }

    total
}

fn colour_index(of: char) -> i32 {
    match of {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => {
            panic!("invalid colour: {}", of);
        }
    }
}

fn preferred_order(of: char) -> i32 {
    match of {
        'r' => 0,
        'o' => 5,
        'y' => 4,
        'g' => 3,
        'b' => 2,
        'v' => 1,
        _ => {
            panic!("invalid colour: {}", of);
        }
    }
}

fn distance_between(here: i32, there: i32) -> i32 {
    let mut diff = there - here;
    if diff <= 0 {
        diff += 6;
    }
    diff
}
