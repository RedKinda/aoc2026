pub const SAMPLE_OUTPUT: i64 = 35332647;

#[derive(Debug)]
enum Op {
    Append(u8),
    Mul(u8),
    Div(u8),
    Replace(u8, u8), // replace digits from A to B
    Octal,           // move to octal representation then treat as decimal
    Backspace,       // remove the last digit
}
impl PartialEq for Op {
    fn eq(&self, other: &Self) -> bool {
        self.ord_num() == other.ord_num()
    }
}

impl Eq for Op {}

impl PartialOrd for Op {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        self.ord_num().partial_cmp(&other.ord_num())
    }
}

impl Ord for Op {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.ord_num().cmp(&other.ord_num())
    }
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

    fn ord_num(&self) -> u8 {
        match self {
            Op::Div(_) => 0,
            Op::Octal => 1,
            Op::Replace(_, _) => 2,
            Op::Mul(_) => 3,
            Op::Append(_) => 4,
            Op::Backspace => 5,
        }
    }
}

fn iter_ops(
    num: u64,
    depth: u64,
    ops: &Vec<Op>,
    dp_contains_or_insert: &mut dyn FnMut(u64, u64) -> bool,
) {
    for op in ops.iter() {
        let new_num = op.apply(num);
        if dp_contains_or_insert(new_num, depth + 1) {
            iter_ops(new_num, depth + 1, ops, dp_contains_or_insert);
        }
    }
}

pub fn run(inp: &str) -> i64 {
    let mut ops = inp.split(' ').map(Op::from_str).collect::<Vec<_>>();
    ops.sort();

    // find all reachable numbers with at most 3 button presses
    // using dp

    let mut dp = [u64::MAX; 10000];

    let mut dp_contains_or_insert = |num, presses| {
        if num > 9999 {
            return false;
        }

        let old_presses = dp[num as usize];
        if presses < old_presses {
            dp[num as usize] = presses;
            true
        } else {
            false
        }
    };

    iter_ops(0, 0, &ops, &mut dp_contains_or_insert);

    dp.iter()
        .enumerate()
        .filter(|(_, count)| **count != u64::MAX)
        .map(|(ind, _)| ind as u64)
        .sum::<u64>() as i64
}
