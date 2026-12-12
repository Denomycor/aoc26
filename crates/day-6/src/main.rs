use std::collections::{HashMap, HashSet};


const INPUT: &str = include_str!("../input.txt");

type ConnMap = HashMap<i32, Vec<i32>>;


fn main() {
    let (conn, width) = parse_input(INPUT);
    println!("{}", conn.keys().count());
    println!("{}", width);
    let r = challenge1(&conn, width);

    println!("Solution 1: {r}");
}


fn parse_input(s: &str) -> (ConnMap, i32) {
    let mut conn = ConnMap::new();
    s.lines().for_each(|s|{
        let idx = s.find("-").expect("Could not find pattern -");
        let a = s[0..idx].parse::<i32>().expect("Could not parse first value of pair");
        s[idx+1..].split(",").for_each(|s|{
            let b = s.parse::<i32>().expect("Could not parse second value of pair");
            let entry = conn.entry(a).or_insert(Vec::new());
            entry.push(b);
            let entry = conn.entry(b).or_insert(Vec::new());
            entry.push(a);
        });
    }); 
    let size = conn.keys().count();
    (conn, (size as f32).sqrt().floor() as i32)
}


fn get_grid<T>(grid: &Vec<T>, x: usize, y: usize, width: usize) -> &T {
    &grid[y*width + x]
}


fn set_grid(grid: &mut Vec<i32>, x: usize, y: usize, width: usize, value: i32) {
    grid[y*width + x] = value;
}


fn get_coords(grid: &Vec<i32>, width: i32, v: i32) -> Option<(i32, i32)>{
    let r1 = grid.iter().zip(0..).filter(|e|{*e.0 == v}).map(|e| {e.1}).next();
    if r1.is_some() {
        let r = r1.unwrap();
        Some((r/width, r%width))
    }else{
        None
    }
}


fn mirror_h(c: (i32, i32), width: i32) -> (i32, i32) {
    (width-1 - c.0, c.1)
}


fn rotcw(c: (i32, i32), width: i32) -> (i32, i32) {
    (width-1-c.1, c.0)
}


fn challenge1(conn: &ConnMap, width: i32) -> i32 {
    let mut grid: Vec<i32> = (0..width*width).map(|_| { -1 }).collect();
    let mut set = HashSet::new();

    let mut staring_n = 1;
    for k in conn.keys() {
        if conn[k].len() == 2 {
            staring_n = *k;
            break;
        }
    }

    set_grid(&mut grid, 0, 0, width as usize, staring_n);
    set.insert(staring_n);
    set_grid(&mut grid, 1, 0, width as usize, conn[&staring_n][0]);
    set.insert(conn[&staring_n][0]);
    set_grid(&mut grid, 0, 1, width as usize, conn[&staring_n][1]);
    set.insert(conn[&staring_n][1]);

    for d in 2..width*2-1 {
        solve(&mut grid, conn, d, &mut set, width as usize);
    }
    let c = (((width-1)/2) as usize, ((width-1)/2) as usize);

    challenge2(&grid, width);
    *get_grid(&grid, c.0, c.1, width as usize)
}


fn challenge2(grid: &Vec<i32>, width: i32) {
    type P = (i32, i32);
    fn m(v1: P, v2: P) -> P {
        (v1.0-v2.0, v1.1-v2.1)
    }
    fn eq(v1: P, v2: P) -> bool {
        v1.0 == v2.0 && v1.1 == v2.1
    }

    let ops: [Box<dyn Fn(P) -> P>; 8] = [
        Box::new(move |c| c),
        Box::new(move |c| rotcw(c, width)),
        Box::new(move |c| rotcw(rotcw(c, width), width)),
        Box::new(move |c| rotcw(rotcw(rotcw(c, width), width), width)),
        Box::new(move |c| mirror_h(c, width)),
        Box::new(move |c| rotcw(mirror_h(c, width), width)),
        Box::new(move |c| rotcw(rotcw(mirror_h(c, width), width), width)),
        Box::new(move |c| rotcw(rotcw(rotcw(mirror_h(c, width), width), width), width)),
    ];

    let o1 = (47,30);
    let o2 = (29,59);
    let o3 = (56,35);

    for op in ops {
        let c1 = op(get_coords(grid, width, 1).unwrap());
        let c2 = op(get_coords(grid, width, 2).unwrap());
        let c3 = op(get_coords(grid, width, 3).unwrap());
        
        let d1 = m(o1,c1);
        let d2 = m(o2,c2);
        let d3 = m(o3,c3);
        if eq(d1, d2) && eq(d2, d3) {
            let mut r = op(get_coords(grid, width, 2026).unwrap());
            r = (r.0+d1.0, r.1+d1.1);
            println!("Solution 2: {}, {}", r.0, r.1);
        }
    }
}


fn solve(grid: &mut Vec<i32>, conn: &ConnMap, diag: i32, placed: &mut HashSet<i32>, width: usize) {

    let is_lower_half = diag >= width as i32;
    let start;
    let end;
    if is_lower_half {
        start = 0;
        end = diag + 1;
    }else{
        start = 1;
        end = diag;
    }

    for x in start..end {
        let y = diag - x;
        if x >= width as i32 || y >= width as i32 {
            continue;
        }
        let top_n = get_grid(grid, x as usize, (y-1) as usize, width);
        let left_n = get_grid(grid, (x-1) as usize, y as usize, width);

        let v = *(conn[top_n].iter().filter(|e|{
           conn[left_n].contains(e) && !placed.contains(e)
        }).next().expect("Couldnt narrow inner to a value"));
        set_grid(grid, x as usize, y as usize, width, v);
        placed.insert(v);

    }

    if !is_lower_half {
        let v = *(conn[get_grid(grid, 0, (diag-1) as usize, width)].iter().filter(|e|{
            !placed.contains(e)
        }).next().expect("Couldnt narrow lower to a value"));
        set_grid(grid, 0, diag as usize, width, v);
        placed.insert(v);

        let v = *(conn[get_grid(grid, (diag-1) as usize, 0, width)].iter().filter(|e|{
            !placed.contains(e)
        }).next().expect("Couldnt narrow right to a value"));
        set_grid(grid, diag as usize, 0, width, v);
        placed.insert(v);
    }

}

