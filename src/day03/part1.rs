pub fn solve(input: &str) -> String {
    let grid: Vec<&[u8]> = input.lines().map(|line| line.as_bytes()).collect();

    let rows = grid.len();
    let cols = grid[0].len();

    let mut squares = 0;

    for r1 in 0..rows {
        for c1 in 0..cols {
            if grid[r1][c1] == b'#' {
                for c2 in (c1 + 1)..cols {
                    if grid[r1][c2] == b'#' {
                        let side = c2 - c1;
                        let r2 = r1 + side;

                        if r2 < rows && grid[r2][c1] == b'#' && grid[r2][c2] == b'#' {
                            squares += 1;
                        }
                    }
                }
            }
        }
    }

    squares.to_string()
}
