
const INPUT: &str = include_str!("../input.txt");


fn main() {
    let (seed, start, len) = parse_input(INPUT);
    let mut s = String::with_capacity((start+len) as usize);
    s.extend(seed.chars());
    solve(&mut s, 1, seed.len(), (start+len) as usize);
    let ans = &s[(start-1) as usize..(start-1+len) as usize];
    println!("Solution 1: {}", ans);
}


fn parse_input(input: &str) -> (&str, i32, i32) {
    let s;
    let start;
    let len;

    let mut it = input.lines();
    s = it.next().unwrap().trim().split(": ").skip(1).next().unwrap();
    start = it.next().unwrap().trim().split(": ").skip(1).next().unwrap().parse::<i32>().unwrap();
    len = it.next().unwrap().trim().split(": ").skip(1).next().unwrap().parse::<i32>().unwrap();
    (s, start, len)
}


fn solve(s: &mut String, n: i32, cur_len: usize, target_len: usize) {
    if cur_len < target_len {
        let start = (n-1) as usize;
        let end = start + n as usize;
        let pat = &s[start..end].chars().rev().collect::<String>();
        s.extend(pat.chars());
        solve(s, n+1, s.len(), target_len);
    }
}

