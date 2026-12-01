use std::collections::HashMap;

pub fn solve(input: &str) -> String {
    let mut map = HashMap::new();

    for line in input.lines() {
        let line = line.to_string();
        let value = map.entry(line.parse().unwrap()).or_insert(0);
        *value += 1;
    }

    let mut sorted: Vec<_> = map.into_iter().collect();

    sorted.sort_by(|(_, a), (_, b)| b.cmp(a));

    let mut result = 1;

    for i in 0..3 {
        if let Some((key, _)) = sorted.get(i) {
            result *= key;
        }
    }

    result.to_string()
}
