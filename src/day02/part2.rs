pub fn solve(input: &str) -> String {
    let pattern = "roygbv";
    let order = "rvbgyo";

    let mut sorted: Vec<char> = input.chars().collect();
    sorted.sort_by_key(|&c| order.find(c));

    let mut current = 0;
    let mut result = 0;

    for char in sorted {
        if let Some(next) = pattern.chars().position(|c| c == char) {
            if current < next {
                result += next - current;
            } else {
                result += next + pattern.len() - current;
            }
            current = next;
        }
    }

    result.to_string()
}
