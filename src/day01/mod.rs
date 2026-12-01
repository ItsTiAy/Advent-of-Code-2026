mod part1;
mod part2;

pub fn run() {
    let input = include_str!("input.txt");
    println!("Part 1: \n{}", part1::solve(input));
    println!("Part 2: \n{}", part2::solve(input));
}
