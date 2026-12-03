use std::collections::HashSet;

pub const SAMPLE_OUTPUT: i64 = 6;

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

    let mut res = HashSet::new();

    for x1 in 0..line_count {
        for y1 in 0..line_len {
            if !lookup(x1, y1) {
                continue;
            }

            for x2 in x1..line_count {
                for y2 in y1..line_len {
                    if x1 == x2 && y1 == y2 {
                        continue;
                    }

                    if !lookup(x2, y2) {
                        continue;
                    }

                    let (diffx, diffy) = (x2 - x1, y2 - y1);

                    let (x3, y3) = (x2 - diffy, y2 + diffx);
                    let (x4, y4) = (x3 - diffx, y3 - diffy);

                    if lookup(x3, y3) && lookup(x4, y4) {
                        let mut points = [(x1, y1), (x2, y2), (x3, y3), (x4, y4)];
                        points.sort();
                        res.insert(points);
                    }
                }
            }
        }
    }

    // for points in &res {
    //     println!("Unique rectangle: {:?}", points);
    // }
    res.len() as i64
}
