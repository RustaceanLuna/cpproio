use std::io::Write;

use cpproio::{input, LineSource, Source};

const SMALL: &[u32] = &[2, 3, 5, 7, 11, 13, 17, 19];

fn modpow(mut x: u32, mut p: u32, m: u32) -> u32 {
    x %= m;
    let mut res = 1;
    let mut a = x;
    while p > 0 {
        if p & 1 == 1 {
            res = ((res as u64 * a as u64) % m as u64) as u32;
        }
        a = ((a as u64 * a as u64) % m as u64) as u32;
        p >>= 1;
    }
    res
}

fn is_prime(x: u32) -> bool {
    if x < 2 {
        return false;
    }
    for &d in SMALL {
        if x == d {
            return true;
        }
        if x % d == 0 {
            return false;
        }
    }

    let s = (x - 1).trailing_zeros();
    let d = (x - 1) >> s;

    for a in [2, 7] {
        let mut k = modpow(a, d, x);
        if k == 1 || k == x - 1 {
            continue;
        }

        let mut composite = true;
        for _ in 1..s {
            k = ((k as u64 * k as u64) % x as u64) as u32;
            if k == x - 1 {
                composite = false;
                break;
            }
        }

        if composite {
            return false;
        }
    }

    true
}

fn main() {
    let mut source = LineSource::new(std::fs::File::open("CAU3.INP").unwrap());
    input! {
        &mut source,
        arr: Vec<u32>,
    }
    let mut ans = arr.iter().filter(|&&x| is_prime(x)).collect::<Vec<_>>();
    ans.sort_unstable();

    std::fs::File::create("CAU3.OUT")
        .unwrap()
        .write_all(
            ans.iter()
                .map(|x| x.to_string())
                .collect::<Vec<_>>()
                .join(" ")
                .as_bytes(),
        )
        .unwrap();
}
