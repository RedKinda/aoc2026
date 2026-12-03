pub const SAMPLE_OUTPUT: i64 = 5;

pub fn run(inp: &str) -> i64 {
    let line_len = inp.find('\n').unwrap();
    let lines = inp.chars().filter(|c| *c != '\n').collect::<Vec<char>>();
    let line_count = lines.len() / line_len;

    let lookup = |x: usize, y: usize| -> bool {
        {
            if x >= line_len {
                return false;
            }
            lines.get(y * line_len + x % line_len) == Some(&'#')
        }
    };

    let mut res = 0;

    for x1 in 0..line_count {
        for y1 in 0..line_len {
            if !lookup(x1, y1) {
                continue;
            }

            for x2 in x1 + 1..line_count {
                let y2 = y1;

                if x1 == x2 && y1 == y2 {
                    continue;
                }

                if !lookup(x2, y2) {
                    continue;
                }

                if x1 != x2 && y1 != y2 {
                    continue;
                }

                let square_width = std::cmp::max(x2 - x1, y2 - y1);

                let (x3, y3) = (x1, y1 + square_width);
                let (x4, y4) = (x2, y2 + square_width);

                if lookup(x3, y3) && lookup(x4, y4) {
                    res += 1;
                    // println!(
                    //     "Found rectangle: ({}, {}), ({}, {}), ({}, {}), ({}, {})",
                    //     x1, y1, x2, y2, x3, y3, x4, y4
                    // );
                }
            }
        }
    }

    res
}
