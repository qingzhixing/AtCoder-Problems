use std::collections::VecDeque;
use std::io::{self, Read};
use std::str::{FromStr, SplitAsciiWhitespace};
use std::{println, vec};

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
    let a: Vec<Vec<usize>> = (0..n)
        .map(|_| (0..n).map(|_| next(tokens)).collect())
        .collect();

    let mut visited: Vec<Vec<bool>> = vec![vec![false; n]; n];
    // row, col, step
    let mut q = VecDeque::<(usize, usize, usize)>::new();

    visited[0][0] = true;
    q.push_back((0, 0, 1));

    // 上下左右
    let d_row = [-1i64, 1, 0, 0];
    let d_col = [0i64, 0, -1, 1];

    while let Some((row, col, step)) = q.pop_front() {
        // end point
        if row == n - 1 && col == n - 1 {
            println!("{step}");
            return;
        }

        // 尝试扩展
        for i in 0..4 {
            let nxt_row = row as i64 + d_row[i];
            let nxt_col = col as i64 + d_col[i];

            // 坐标非法
            if nxt_row < 0 || nxt_row >= n as i64 || nxt_col < 0 || nxt_col >= n as i64 {
                continue;
            }

            let (nxt_row, nxt_col) = (nxt_row as usize, nxt_col as usize);

            // 已经访问过
            if visited[nxt_row][nxt_col] {
                continue;
            }

            // 能走到
            let current_hardness = a[row][col];
            let next_hardness = a[nxt_row][nxt_col];

            let need_smaller = (step + 1) % 2 == 0;

            let can_move = if need_smaller {
                next_hardness < current_hardness // 下一步是偶数编号，必须更小
            } else {
                next_hardness > current_hardness // 下一步是奇数编号，必须更大
            };

            if can_move {
                visited[nxt_row][nxt_col] = true;
                q.push_back((nxt_row, nxt_col, step + 1));
            }
        }
    }

    println!("-1");
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut tokens = input.split_ascii_whitespace();

    solution(&mut tokens);
}
