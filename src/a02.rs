use std::{
    iter,
    ops::Mul,
    simd::{
        Select as _,
        cmp::{SimdPartialEq, SimdPartialOrd},
        num::SimdInt as _,
        u8x64,
    },
};

pub const SAMPLE_OUTPUT: i64 = 16;

pub fn runnaive(inp: &str) -> i64 {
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

pub fn runsimdslow(inp: &str) -> i64 {
    let inp_len = inp.len() - 1;
    let inp_bytes = unsafe { inp.as_bytes().get_unchecked(..inp_len) };

    let full_chunks = inp_len / 64;

    let mut total: u64 = 0;

    let convert = |slice: [u8; 64]| {
        let letters = u8x64::from_array(slice);

        let r_splat = u8x64::splat('r' as u8);
        let o_splat = u8x64::splat('o' as u8);
        let y_splat = u8x64::splat('y' as u8);
        let g_splat = u8x64::splat('g' as u8);
        let b_splat = u8x64::splat('b' as u8);
        let v_splat = u8x64::splat('v' as u8);
        let z_splat = u8x64::splat('z' as u8); // fake!

        let masker_r = letters.simd_eq(r_splat);
        let masker_o = letters.simd_eq(o_splat);
        let masker_y = letters.simd_eq(y_splat);
        let masker_g = letters.simd_eq(g_splat);
        let masker_b = letters.simd_eq(b_splat);
        let masker_v = letters.simd_eq(v_splat);
        let masker_z = letters.simd_eq(z_splat); // fake!

        let r_num = u8x64::splat(0);
        let o_num = u8x64::splat(1);
        let y_num = u8x64::splat(2);
        let g_num = u8x64::splat(3);
        let b_num = u8x64::splat(4);
        let v_num = u8x64::splat(5);
        let z_num = u8x64::splat(6); // fake!

        // we do masker_r*r_num + masker_o*o_num etc
        let arr = (masker_r.to_simd().cast() & r_num)
            + (masker_o.to_simd().cast() & o_num)
            + (masker_y.to_simd().cast() & y_num)
            + (masker_g.to_simd().cast() & g_num)
            + (masker_b.to_simd().cast() & b_num)
            + (masker_v.to_simd().cast() & v_num)
            + (masker_z.to_simd().cast() & z_num); // fake!

        let arr = arr.to_array();
        arr
    };

    for i in 0..full_chunks {
        let offset = i * 64;
        let slice = unsafe {
            inp_bytes
                .get_unchecked(offset..offset + 64)
                .try_into()
                .unwrap_unchecked()
        };

        let arr = convert(slice);

        for mut new_num in arr {
            let current = (total % 6) as u8;

            if new_num <= current {
                new_num += 6;
            }

            total += (new_num - current) as u64;
        }
    }

    // remainder
    {
        let mut slice_filled = ['z' as u8; 64];
        // let slice = &inp_bytes[full_chunks * 64..];
        slice_filled[..inp_len % 64].copy_from_slice(&inp_bytes[full_chunks * 64..]);

        let arr = convert(slice_filled);

        for new_num in &arr[..inp_len % 64] {
            let mut new_num = *new_num;
            let current = (total % 6) as u8;

            if new_num <= current {
                new_num += 6;
            }

            total += (new_num - current) as u64;
        }
    }

    total as i64
}

pub fn run(inp: &str) -> i64 {
    let inp_len = inp.len() - 1;
    if inp.len() < 64 {
        return runnaive(inp);
    }

    let inp_bytes = unsafe { inp.as_bytes().get_unchecked(..inp_len) };

    // we take the input load into simd, convert to numbers, then copy, shift by 1 do simd_ge and count how many loops we find
    // windows move by 63 instead of 64 because we need the last number of previous run
    // we count loops then add the last number to the total or something
    // we dont need exact numbers so we use ((b + 7) ^ 12) - 117 to convert them to the correct order

    let full_chunks = inp_len / 64;

    let convert = |slice: [u8; 64]| {
        let simd = u8x64::from_array(slice);
        // roygbv -> [0, 5, 23, 237, 240, 252] (relies on u8 wrapping + unsigned compare)
        ((simd + u8x64::splat(7)) ^ u8x64::splat(12)) - u8x64::splat(117)
    };

    let mut leftover = 0;
    let mut loops = 0;

    for i in 0..full_chunks {
        let offset = (i * 64).saturating_sub(1);
        let slice = unsafe {
            inp_bytes
                .get_unchecked(offset..offset + 64)
                .try_into()
                .unwrap_unchecked()
        };

        let arr = convert(slice);
        let arr_shifted = arr.shift_elements_right::<1>(leftover);
        leftover = arr[63];

        loops += arr.simd_le(arr_shifted).to_bitmask().count_ones() as usize;
    }

    // remainder
    let remainder = {
        let offset = (full_chunks * 64).saturating_sub(1);
        let slice = {
            let mut slice_filled = ['z' as u8; 64];
            // slice_filled[..inp_len % 64 + 1].copy_from_slice(&inp_bytes[offset..]);
            unsafe {
                let n = inp_len % 64 + 1;
                core::ptr::copy_nonoverlapping(
                    inp_bytes.as_ptr().add(offset),
                    slice_filled.as_mut_ptr(),
                    n,
                );
            }

            slice_filled
        };

        let arr = convert(slice);
        let arr_shifted = arr.shift_elements_right::<1>(leftover);
        let bitmask = arr.simd_le(arr_shifted).to_bitmask();
        // in the bitmask, we need to trim the ending, which is & 111111110000
        let bitmask_shift = u64::MAX >> (64 - (inp_len % 64 + 1));
        let bitmask = bitmask & bitmask_shift;
        loops += bitmask.count_ones() as usize;

        // remainder is the last letter
        unsafe {
            let last_letter = inp_bytes.get_unchecked(inp_len - 1);
            match last_letter {
                b'r' => 0,
                b'o' => 1,
                b'y' => 2,
                b'g' => 3,
                b'b' => 4,
                b'v' => 5,
                _ => std::hint::unreachable_unchecked(),
            }
        }
    };

    (loops * 6 + remainder - 6) as i64
}
