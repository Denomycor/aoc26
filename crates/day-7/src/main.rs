use std::collections::HashMap;

use crate::Rule::Abs;

const INPUT: &str = include_str!("../input.txt");

type RuleMap<'a> = HashMap<&'a str, Rule<'a>>;
type Coord = (i32, i32);


enum Rule<'a> {
    Abs(Coord),
    Rel(Coord, &'a str),
    Bet(&'a str, &'a str)
}


fn main() {
    let mut rules = parse_input(INPUT);
    let r = challenge1(&mut rules, "NBG");
    println!("Solution 1: {}, {}", r.0, r.1);
}


fn parse_coords(s: &str) -> Coord{
    let mut iter = s.split(",");
    let x = iter.next().unwrap().parse::<i32>().expect("Error parsing x");
    let y = iter.next().unwrap().parse::<i32>().expect("Error parsing y");
    (x,y)
}


fn parse_input<'a>(s: &'a str) -> RuleMap<'a> {
    let mut rules: RuleMap = HashMap::new();
    for line in s.lines() {
        let mut iter = line.trim().split_whitespace();
        let Some(id) = iter.next() else {
            panic!("Couldnt parse");
        };
        iter.next();
        match iter.next().expect("Couldnt parse") {
            "at" => {
                let coord_str = iter.next().unwrap();
                rules.insert(id, Rule::Abs(parse_coords(coord_str)));
            }
            "between" => {
                let other_id1 = iter.next().unwrap();
                iter.next();
                let other_id2 = iter.next().unwrap();
                rules.insert(id, Rule::Bet(other_id1, other_id2));
            }
            coord_str => {
                iter.next();
                let other_id = iter.next().unwrap();
                rules.insert(id, Rule::Rel(parse_coords(coord_str), other_id));
            }
        };
    }
    rules
}


fn challenge1<'a>(rules: &mut RuleMap<'a>, id: &'a str) -> Coord {
    match rules[id] {
        Rule::Abs(c) => c,
        Rule::Rel(c, o) => {
            let coords = challenge1(rules, o);
            let coords = (c.0 + coords.0, c.1 + coords.1);
            rules.insert(id, Abs(coords));
            coords
        },
        Rule::Bet(o1, o2) => {
            let coords1 = challenge1(rules, o1);
            let coords2 = challenge1(rules, o2);
            let half_step = ((coords1.0 - coords2.0)/2, (coords1.1 - coords2.1)/2);
            let coords = (coords2.0 + half_step.0, coords2.1 + half_step.1);
            rules.insert(id, Abs(coords));
            coords
        },
    }
}

