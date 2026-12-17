//! Two-state, binary HMM with exact integer products (length <= 16).
use std::cmp::Reverse;
const INIT: [u64; 2] = [3, 1];
const TRANS: [[u64; 2]; 2] = [[3, 1], [1, 3]];
const EMIT: [[u64; 2]; 2] = [[3, 1], [1, 3]];

fn better((score, code): (u64, u64)) -> (Reverse<u64>, u64) {
    (Reverse(score), code)
}

fn decode(obs: &[usize]) -> (u64, u64) {
    assert!((1..=16).contains(&obs.len()) && obs.iter().all(|&o| o < 2));
    let mut row = std::array::from_fn::<_, 2, _>(|s| (INIT[s] * EMIT[s][obs[0]], s as u64));
    for &o in &obs[1..] {
        row = std::array::from_fn(|s| {
            (0..2).map(|p| {
                let (score, code) = row[p];
                (score * TRANS[p][s] * EMIT[s][o], 2 * code + s as u64)
            }).min_by_key(|&it| better(it)).unwrap()
        });
    }
    row.into_iter().min_by_key(|&it| better(it)).unwrap()
}

fn oracle(obs: &[usize]) -> (u64, u64) {
    (0..(1u64 << obs.len())).map(|code| {
        let mut prev = 0;
        let mut score = 1;
        for (i, &o) in obs.iter().enumerate() {
            let s = ((code >> (obs.len() - 1 - i)) & 1) as usize;
            if s == prev { score *= 3; }
            if s == o { score *= 3; }
            prev = s;
        }
        (score, code)
    }).min_by_key(|&it| better(it)).unwrap()
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("--test") {
        let mut count = 0;
        for n in 1..=8 {
            for bits in 0..(1usize << n) {
                let obs: Vec<usize> = (0..n).rev().map(|i| (bits >> i) & 1).collect();
                assert_eq!(decode(&obs), oracle(&obs));
                count += 1;
            }
        }
        println!("passed {count} oracle cases");
    } else {
        let obs = [0, 0, 1, 1, 1, 0];
        let (score, code) = decode(&obs);
        println!("path={code:0width$b} numerator={score}", width = obs.len());
    }
}
