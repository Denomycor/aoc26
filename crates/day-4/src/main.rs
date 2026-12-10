
const INPUT: &str = include_str!("../input.txt");


type AsciiStr = Vec<u8>;


fn main() {
    let result: usize = INPUT.lines().map(|s: &str| -> usize{
        let r = s.as_bytes().iter().copied().collect::<AsciiStr>();
        challenge1(&r)
    }).sum();

    println!("Solution 1: {result}");

    let bytes: AsciiStr = INPUT
    .lines()
    .flat_map(|line| line.as_bytes().iter().copied())
    .collect();

    println!("Solution 2: {}", challenge1(&bytes));
}


// fn get_char(s: &AsciiStr, i: usize, dist: usize) -> u8 {
//     // select candidates for this index
//     (0..s.len()).filter(|ei| {ei % dist == i}).map(|ei|{ s[ei] })
//     // pick char from candidates
//     .fold(b'?', |acc, e|{
//         if acc == b'x' { b'x' }
//         else if e == b'?' { acc }
//         else if acc == b'?' { e }
//         else if acc == e { acc }
//         else { b'x'}
//     })
// }


fn get_char_optimized(s: &AsciiStr, i: usize, dist: usize) -> u8 {
    let mut cycles = 0;
    let mut acc = b'?';
    loop {
        let idx = dist * cycles + i;
        if idx >= s.len()-1 { return acc; }
        cycles += 1;
        let e = s[idx];

        acc = if acc == b'x' { b'x' }
        else if e == b'?' { acc }
        else if acc == b'?' { e }
        else if acc == e { acc }
        else { b'x'};

        if acc == b'x' { return acc; }
    }
}


// fn has_invalid_char(patt: &AsciiStr) -> bool {
//     patt.iter().find(|e| {**e == b'x'}).is_some()
// }


// fn valid_patt_to_str(s: &AsciiStr, patt: &AsciiStr) -> bool {
//     let mut it = patt.iter().cycle();
//     for c in s {
//         let cpatt = it.next().unwrap();
//         if *cpatt != *c && *cpatt != b'?' && *c != b'?' {
//             return false;
//         }
//     }
//     true
// }


// fn print_ascii_str(s: &AsciiStr) {
//     for c in s {
//         print!("{}", *c as char);
//     }
//     println!();
// }


fn challenge1(s: &AsciiStr) -> usize {
    'dist_lbl: for dist in 1..s.len() {
        // let patt = (0..dist).map(|i| -> u8 {
        //     get_char_optimized(s, i, dist)
        // }).collect::<AsciiStr>();
        for i in 0..dist {
            if get_char_optimized(s, i, dist) == b'x'{
                continue 'dist_lbl
            }
        }
        return dist
        // if !has_invalid_char(&patt){
        //     return dist;
        // }
        // if has_invalid_char(&patt) {
        //     continue;
        // }
        // if valid_patt_to_str(s, &patt) {
        //     return dist;
        // }
    }
    s.len()
}

