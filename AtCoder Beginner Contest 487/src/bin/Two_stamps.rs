use std::io::{self, Read};
use std::str::{FromStr, SplitAsciiWhitespace};

#[allow(dead_code)]
fn next<T: FromStr>(tokens: &mut SplitAsciiWhitespace) -> T {
    tokens.next().unwrap().parse().ok().unwrap()
}

#[allow(dead_code)]
fn next_str(tokens: &mut SplitAsciiWhitespace) -> Vec<char> {
    tokens.next().unwrap().chars().collect()
}

fn solution(tokens: &mut SplitAsciiWhitespace) {
    let n: usize = next(tokens);
    let m: usize = next(tokens);
    let mut s: Vec<(i64, i64)> = (0..n).map(|_| (next(tokens), next(tokens))).collect();
    let mut t: Vec<(i64, i64)> = (0..m).map(|_| (next(tokens), next(tokens))).collect();

    if m < n || m > 2 * n {
        println!("-1");
        return;
    }

    s.sort_unstable();
    t.sort_unstable();

    let k1 = (t[0].0 - s[0].0, t[0].1 - s[0].1);
    let k2 = (t[m - 1].0 - s[n - 1].0, t[m - 1].1 - s[n - 1].1);

    // 模拟操作
    let mut simulate = Vec::<(i64, i64)>::new();
    for &(r, c) in &s {
        simulate.push((r + k1.0, c + k1.1));
        simulate.push((r + k2.0, c + k2.1));
    }
    simulate.sort_unstable();
    simulate.dedup();

    // 验证答案
    if simulate != t {
        println!("-1");
        return;
    }

    // 无需最小化 op
    println!("2");
    println!("{} {}", k1.0, k1.1);
    println!("{} {}", k2.0, k2.1);
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut tokens = input.split_ascii_whitespace();

    solution(&mut tokens);
}
