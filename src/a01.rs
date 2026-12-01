use std::collections::HashMap;

pub const SAMPLE_OUTPUT: i64 = 186276;

pub fn run(inp: &str) -> i64 {
    let res = inp.split('\n').fold(HashMap::new(), |mut map, line| {
        if line.len() == 0 {
            return map;
        }
        
        let num: i64 = line.parse().expect("meow");
        *map.entry(num).or_insert(0) += 1;
        map
    });

    let mut v: Vec<(i64, u64)> = res.into_iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1));
    let (a, b, c) = (v[0].0, v[1].0, v[2].0);
    a * b * c
}
