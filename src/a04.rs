pub const SAMPLE_OUTPUT: i64 = 16;

pub fn run(inp: &str) -> i64 {
    let mut total = 0;

    let mut instructions = ['*'; 16];

    'lines: for line in inp.lines() {
        'inscount: for inscount in 1..line.len() + 1 {
            let instructions = unsafe { instructions.get_unchecked_mut(..inscount) };
            instructions.fill('*');

            for window in line.as_bytes().chunks(inscount) {
                for i in 0..window.len() {
                    if window[i] == b'?' {
                        continue;
                    }

                    unsafe {
                        if instructions.get_unchecked(i) == &'*' {
                            let s = instructions.get_unchecked_mut(i);
                            *s = window[i] as char;
                            continue;
                        }

                        if instructions.get_unchecked(i) == &(window[i] as char) {
                            continue;
                        }
                    }

                    // if we reach here, its a conflict and we need to up the inscount
                    continue 'inscount;
                }
            }

            // we reached here, its valid!
            total += inscount as i64;
            // println!(
            //     "Valid inscount for {}: {}, instructions {}",
            //     line,
            //     inscount,
            //     instructions.iter().collect::<String>()
            // );
            continue 'lines;
        }

        // panic!("oops: {}", line);
    }

    total
}
