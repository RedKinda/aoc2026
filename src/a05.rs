pub const SAMPLE_OUTPUT: i64 = 4268;

#[derive(Debug)]
enum Op {
    Append(u8),
    Mul(u8),
    Div(u8),
    Replace(u8, u8), // replace digits from A to B
    Octal,           // move to octal representation then treat as decimal
    Backspace,       // remove the last digit
}

impl Op {
    fn apply(&self, num: u64) -> u64 {
        match self {
            Op::Append(d) => num * 10 + *d as u64,
            Op::Mul(d) => num * *d as u64,
            Op::Div(d) => num / *d as u64,
            Op::Replace(a, b) => {
                let stringified = num.to_string();
                let replaced = stringified
                    .chars()
                    .map(|c| {
                        if c as u8 == (*a + b'0') {
                            (*b + b'0') as char
                        } else {
                            c
                        }
                    })
                    .collect::<String>();
                replaced.parse::<u64>().unwrap()
            }
            Op::Octal => {
                let octal_string = format!("{:o}", num);
                octal_string.parse::<u64>().unwrap()
            }
            Op::Backspace => {
                // same as /10
                num / 10
            }
        }
    }

    fn from_str(s: &str) -> Self {
        let s = s.trim().trim_prefix('[').trim_suffix(']');

        match s {
            "bksp" => Op::Backspace,
            "oct" => Op::Octal,
            o if s.contains("->") => {
                let mut chars = o.chars();
                let lhs = chars.next().unwrap();
                let rhs = chars.last().unwrap();
                Op::Replace(lhs as u8 - b'0', rhs as u8 - b'0')
            }
            o if s.starts_with('*') => {
                let d = o.chars().nth(1).unwrap();
                Op::Mul(d as u8 - b'0')
            }
            o if s.starts_with('/') => {
                let d = o.chars().nth(1).unwrap();
                Op::Div(d as u8 - b'0')
            }
            o if s.len() == 1 => {
                let d = o.chars().next().unwrap();
                Op::Append(d as u8 - b'0')
            }
            _ => {
                panic!("Invalid operation string: {}", s)
            }
        }
    }
}

pub fn run(inp: &str) -> i64 {
    let ops = inp.split(' ').map(Op::from_str).collect::<Vec<_>>();

    // find all reachable numbers with at most 3 button presses
    // using dp

    let mut dp = vec![(0, 0)]; // (reached_num, num_presses)

    let mut dp_contains_or_insert = |num, presses| {
        // sorted, binseatch by .0
        match dp.binary_search_by_key(&num, |&(n, _)| n) {
            Ok(pos) => {
                // update num_presses to min(old, new), then return true if updated
                let old_presses = dp[pos].1;
                if presses < old_presses {
                    dp[pos].1 = presses;
                    true
                } else {
                    false
                }
            }
            Err(pos) => {
                dp.insert(pos, (num, presses));
                true
            }
        }
    };

    for o1 in &ops {
        let num1 = o1.apply(0);
        if dp_contains_or_insert(num1, 1) {
            println!("Reached number: {} with op {:?}", num1, o1);
            for o2 in &ops {
                let num2 = o2.apply(num1);
                if dp_contains_or_insert(num2, 2) {
                    println!("  Reached number: {} with op {:?}", num2, o2);
                    for o3 in &ops {
                        let num3 = o3.apply(num2);
                        if dp_contains_or_insert(num3, 3) {
                            println!("    Reached number: {} with op {:?}", num3, o3);
                        } else {
                            println!("    Failed to reach number: {} with op {:?}", num3, o3);
                        }
                    }
                }
            }
        }
    }

    for num in &dp {
        println!("Reached number: {}", num.0);
    }
    dp.iter().map(|&(num, _)| num).sum::<u64>() as i64
}
