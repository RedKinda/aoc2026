pub const SAMPLE_OUTPUT: i64 = 16;

pub fn run(inp: &str) -> i64 {
    let mut total = 0;
    for c in inp.chars() {
        let mut new_num = match c {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            '\n' => continue,
            _ => unreachable!(),
        };

        let current = total % 6;
        
        if new_num <= current {
            new_num += 6;
        }

        total += new_num - current;
    }

    total
}
