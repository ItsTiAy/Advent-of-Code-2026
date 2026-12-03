use std::collections::HashSet;

pub fn solve(input: &str) -> String {
    let mut points: Vec<(isize, isize)> = Vec::new();

    for (r, line) in input.lines().enumerate() {
        for (c, ch) in line.bytes().enumerate() {
            if ch == b'#' {
                points.push((r as isize, c as isize));
            }
        }
    }

    let point_set: HashSet<(isize, isize)> = points.iter().copied().collect();

    let mut squares = 0;

    for i in 0..points.len() {
        for j in 0..points.len() {
            let (r1, c1) = points[i];
            let (r2, c2) = points[j];

            let dr = r2 - r1;
            let dc = c2 - c1;

            if dr > 0 && dc >= 0 {
                let p3 = (r1 - dc, c1 + dr);
                let p4 = (r2 - dc, c2 + dr);

                if point_set.contains(&p3) && point_set.contains(&p4) {
                    squares += 1;
                }
            }
        }
    }

    squares.to_string()
}
