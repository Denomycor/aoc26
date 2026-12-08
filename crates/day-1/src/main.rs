use std::collections::HashMap;

const INPUT: &str = include_str!("../input.txt");


fn main() {
    let  map = setup();
    challenge1(&map);
    challenge2(&map);
}


fn setup() -> HashMap<i32, i32> {
    let mut counts = HashMap::new();

    INPUT.lines().map(|e|{
        e.parse::<i32>().unwrap()
    }).for_each(|e|{
        let c = counts.entry(e).or_insert(0);
        *c += 1;
    });

    counts
}


fn challenge1(counts: &HashMap<i32, i32>) {
    let mut solutions = Vec::new();
    solutions.push(find_most_occuring(&counts, &solutions));
    solutions.push(find_most_occuring(&counts, &solutions));
    solutions.push(find_most_occuring(&counts, &solutions));

    println!("Solution 1: {}", solutions.iter().fold(1, |acc, i|{
        acc * i
    }));
}


fn challenge2(counts: &HashMap<i32, i32>) {
    let mut solutions = Vec::new();
    solutions.push(find_least_occuring(&counts, &solutions));
    solutions.push(find_least_occuring(&counts, &solutions));
    solutions.push(find_least_occuring(&counts, &solutions));

    println!("Solution 2: {}", solutions.iter().fold(1, |acc, i|{
        acc * i
    }));
}


fn find_most_occuring(counts: &HashMap<i32, i32>, excludes: &Vec<i32>) -> i32 {
    counts.iter().fold(*counts.iter().next().unwrap().0, | acc, kv| -> i32 {
        match excludes.contains(kv.0) {
            true => acc,
            false => {
                if counts[&acc] > counts[kv.0]{
                    acc
                }else{
                    *kv.0
                }
            }
        }
    })
}


fn find_least_occuring(counts: &HashMap<i32, i32>, excludes: &Vec<i32>) -> i32 {
    counts.iter().fold(*counts.iter().next().unwrap().0, | acc, kv| -> i32 {
        match excludes.contains(kv.0) {
            true => acc,
            false => {
                if counts[&acc] < counts[kv.0]{
                    acc
                }else{
                    *kv.0
                }
            }
        }
    })
}

