use std::{
    collections::HashMap,
    ops::{Mul as _, Sub as _},
    simd::{Mask, num::SimdUint as _, u8x64, u16x4, u16x64, u64x4},
};

pub const SAMPLE_OUTPUT: i64 = 186276;

pub fn run_slow(inp: &str) -> i64 {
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

struct OffsetGen {
    offset: usize,
    count_full: isize,
    inp_len: usize,
}
impl OffsetGen {
    fn new(inp_len: usize) -> Self {
        Self {
            offset: 0,
            count_full: (inp_len as isize / 64) + 1,
            inp_len,
        }
    }
}
impl Iterator for OffsetGen {
    type Item = (usize, Mask<i8, 64>);

    #[inline(always)]
    fn next(&mut self) -> Option<Self::Item> {
        self.count_full -= 1;
        let ret_offset = self.offset;
        self.offset += 64;
        if self.count_full > 0 {
            Some((ret_offset, Mask::splat(true)))
        } else if self.count_full == 0 {
            // return offset with partial mask
            let remaining = self.inp_len - ret_offset;
            let mut m = Mask::splat(false);
            for i in 0..remaining {
                m.set(i, true);
            }
            Some((ret_offset, m))
        } else {
            None
        }
    }
}
pub fn run(inp: &str) -> i64 {
    if inp.as_bytes()[3] != b'\n' {
        return run_slow(inp);
    }

    let mut nums = [0; 1000];

    let mut offset_gen = OffsetGen::new(inp.len());

    for (offset, mask) in &mut offset_gen {
        let is_full = mask.all();
        let reader = u8x64::load_select(&inp.as_bytes()[offset..], mask, u8x64::splat('0' as u8));

        let subber = u8x64::from_array([
            '0' as u8, '0' as u8, '0' as u8, 0, '0' as u8, '0' as u8, '0' as u8, 0, '0' as u8,
            '0' as u8, '0' as u8, 0, '0' as u8, '0' as u8, '0' as u8, 0, '0' as u8, '0' as u8,
            '0' as u8, 0, '0' as u8, '0' as u8, '0' as u8, 0, '0' as u8, '0' as u8, '0' as u8, 0,
            '0' as u8, '0' as u8, '0' as u8, 0, '0' as u8, '0' as u8, '0' as u8, 0, '0' as u8,
            '0' as u8, '0' as u8, 0, '0' as u8, '0' as u8, '0' as u8, 0, '0' as u8, '0' as u8,
            '0' as u8, 0, '0' as u8, '0' as u8, '0' as u8, 0, '0' as u8, '0' as u8, '0' as u8, 0,
            '0' as u8, '0' as u8, '0' as u8, 0, '0' as u8, '0' as u8, '0' as u8, 0,
        ]);

        let subbed = reader.sub(subber);
        let bigger: u16x64 = subbed.cast();

        let multiplier = u16x64::from_array([
            100, 10, 1, 0, 100, 10, 1, 0, 100, 10, 1, 0, 100, 10, 1, 0, 100, 10, 1, 0, 100, 10, 1,
            0, 100, 10, 1, 0, 100, 10, 1, 0, 100, 10, 1, 0, 100, 10, 1, 0, 100, 10, 1, 0, 100, 10,
            1, 0, 100, 10, 1, 0, 100, 10, 1, 0, 100, 10, 1, 0, 100, 10, 1, 0,
        ]);

        let multiplied = bigger.mul(multiplier);
        let multiplied = multiplied.as_array();
        let multiplied: [[u16; 4]; 16] = unsafe {
            multiplied
                .as_chunks_unchecked::<4>()
                .try_into()
                .unwrap_unchecked()
        };

        // println!("multiplied: {:?}", multiplied);
        for chunk in multiplied {
            let num = u16x4::from_array(chunk);

            let num: u64 = unsafe { core::mem::transmute::<_, u64>(num) }
                .wrapping_mul(0x0001_0001_0001_0001)
                >> 48;

            //  println!("num: {}, i: {}", num, i);
            if !is_full && num == 0 {
                continue;
            }

            unsafe {
                let n = nums.get_unchecked_mut(num as usize);
                *n += 1;
            }
        }
    }

    // iter and find top 3
    let top = {
        let mut top = [(0, 0); 3];
        for (i, &count) in nums.iter().enumerate() {
            if count > top[0].1 {
                top[2] = top[1];
                top[1] = top[0];
                top[0] = (i, count);
            } else if count > top[1].1 {
                top[2] = top[1];
                top[1] = (i, count);
            } else if count > top[2].1 {
                top[2] = (i, count);
            }
        }
        top
    };

    let multiplier = u64x4::from_array([top[0].0 as u64, top[1].0 as u64, top[2].0 as u64, 1]);
    let res = multiplier.reduce_product();

    //  println!(
    //     "count of 106 890 643: {:?}",
    //     (
    //         heap.get_count(106),
    //         heap.get_count(890),
    //         heap.get_count(643)
    //     )
    // );

    res as i64
}
