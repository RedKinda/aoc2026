pub const SAMPLE_OUTPUT: i64 = 32;

pub fn run(inp: &str) -> i64 {
    let mut total = 0;
    let mut chars = inp.chars().filter(|c| *c != '\n').collect::<Vec<_>>();
    chars.sort_by_key(|a| match a {
        'r' => 0,
        'v' => 1,
        'b' => 2,
        'g' => 3,
        'y' => 4,
        'o' => 5,
        _ => unreachable!(),
    });

    for c in chars.iter() {
        let mut new_num = match *c {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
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
