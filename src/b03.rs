use std::collections::HashSet;

pub const SAMPLE_OUTPUT: i64 = 6;

pub fn run(inp: &str) -> i64 {
    let line_len = inp.find('\n').unwrap();
    let inp = inp.as_bytes();

    let index_for = |x: usize, y: usize| -> usize { (y * (line_len + 1)) + x % line_len };
    let index_of = |index: usize| -> (usize, usize) {
        let y = index / (line_len + 1);
        let x = index % (line_len + 1);
        (x, y)
    };

    let lookup = |x: usize, y: usize| -> bool {
        {
            if x >= line_len {
                return false;
            }
            inp.get(index_for(x, y)) == Some(&b'#')
        }
    };

    let mut hits = [(0, 0); 143 * 143];
    let mut hit_count = 0;

    for (i, t) in inp.iter().enumerate() {
        if t == &b'#' {
            hits[hit_count] = index_of(i);
            hit_count += 1;
        }
    }

    let hits = &hits[..hit_count];

    let mut res = 0;

    for (i1, (x1, y1)) in hits.iter().copied().enumerate() {
        // if !lookup(x1, y1) {
        //     continue;
        // }

        for (i2, (x2, y2)) in hits[i1 + 1..].iter().copied().enumerate() {
            // if !lookup(x2, y2) {
            //     continue;
            // }

            if x2 <= x1 {
                continue;
            }

            let (diffx, diffy) = (x2 - x1, y2 - y1);

            if diffy > x2 {
                continue;
            }

            let (x3, y3) = (x2 - diffy, y2 + diffx);

            if diffx > x3 || diffy > y3 {
                continue;
            }
            let (x4, y4) = (x3 - diffx, y3 - diffy);

            if lookup(x3, y3) && lookup(x4, y4) {
                res += 1;
                // println!(
                //     "Found rectangle: ({}, {}), ({}, {}), ({}, {}), ({}, {})",
                //     x1, y1, x2, y2, x3, y3, x4, y4
                // );
            }
        }
    }

    // for points in &res {
    //     println!("Unique rectangle: {:?}", points);
    // }
    res
}
