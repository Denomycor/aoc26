use std::collections::HashMap;


const INPUT: &str = include_str!("../input.txt");


fn main() {
    challenge1();
    challenge2();
}


fn mapper(c: char) -> i32 {
    match c {
        'r' => 1,
        'o' => 2,
        'y' => 3,
        'g' => 4,
        'b' => 5,
        'v' => 6,
        _ => panic!("Unexpected char")
    }
}


fn challenge1() {
    let mut dist = 0;
    let mut current = 1;
    INPUT.trim_end().chars().map(mapper).for_each(|i|{
        let add = (i - current as i32).rem_euclid(6);
        dist += if add == 0 { 6 } else { add };
        current = i;
    });

    println!("Solution 1: {dist}")
}


fn challenge2() {
    let mut dist = 1;
    let mut total = 0;
    let mut dict = HashMap::from([
        (1,0),
        (2,0),
        (3,0),
        (4,0),
        (5,0),
        (6,0),
    ]);
    INPUT.trim_end().chars().for_each(|e: char|{
        let v = dict.get_mut(&mapper(e)).unwrap();
        *v += 1;
        total += 1;
    });

    for i in [1, 6, 5, 4, 3, 2, 1] {
        dist += dict[&i] * 6 -1;
        total -= dict[&i];
        if total == 0 {
            break;
        }
    }

    println!("Solution 2: {dist}")
}
