pub fn solve(input: &str) -> String {
    let mut total = 0;

    for line in input.lines() {
        let bytes = line.as_bytes();
        let n = bytes.len();

        'len_loop: for len in 1..=n {
            for offset in 0..len {
                let mut expected: Option<u8> = None;

                for &b in bytes.iter().skip(offset).step_by(len) {
                    if b != b'?' {
                        match expected {
                            None => expected = Some(b),
                            Some(ch) if ch != b => continue 'len_loop,
                            _ => {}
                        }
                    }
                }
            }

            total += len;
            break;
        }
    }

    total.to_string()
}
