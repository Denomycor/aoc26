
const INPUT: &str = include_str!("../input.txt");


type Grid = Vec<&'static str>;


fn main() {
    let grid = INPUT.lines().collect::<Grid>();
    let h = grid.len();
    let w = grid[0].len();
    challenge1(&grid, w, h);
    challenge2(&grid, w, h);
}


fn is_tree(x: usize, y: usize, grid: &Grid) -> bool {
    *(grid[y].as_bytes().get(x).expect("Failed to read ASCII char")) == b'#'
}


fn in_grid(x: i32, y: i32, w: usize, h: usize) -> bool {
    x < w as i32 && y < h as i32 &&
    x >= 0 && y>= 0
}


fn min(x: usize, y: usize) -> usize {
    if x < y {x} else {y}
}


fn challenge1(grid: &Grid, w: usize, h: usize){
    let mut count = 0;
    for y in 0..(h-1) {
        for x in 0..(w-1){
            if is_tree(x, y, grid){
                for len in 1..min(h-y, w-x) {
                    if is_tree(x+len, y, grid) &&
                       is_tree(x+len, y+len, grid) &&
                       is_tree(x, y+len, grid) 
                    {
                        count += 1;
                    }
                }
            }
        }
    }

    println!("Solution 1: {count}")
}


fn challenge2(grid: &Grid, w: usize, h: usize){
    let mut count = 0;
    for y in 0..(h-1) {
        for x in 0..(w-1){
            if is_tree(x, y, grid){
                count += seek_squares(grid, w, h, x, y);
            }
        }
    }

    println!("Solution 1: {count}")
}


// Assume CW ordering
fn seek_squares(grid: &Grid, w: usize, h: usize, x: usize, y: usize) -> i32{
    let mut count = 0;
    for oy in y..h {
        for ox in x+1..w {
            if is_tree(ox, oy, &grid){
                let relative = (ox as i32 - x as i32, oy as i32 - y as i32);
                let lr = (
                    ox as i32 - relative.1,
                    oy as i32 + relative.0,
                );
                let ll = (
                    x as i32 - relative.1,
                    y as i32 + relative.0
                );
                if in_grid(lr.0, lr.1, w, h) && in_grid(ll.0, ll.1, w, h){
                    if is_tree(lr.0 as usize, lr.1 as usize, &grid) && is_tree(ll.0 as usize, ll.1 as usize, &grid){
                        count += 1;
                    }
                }
            }
        }
    }
    count
}

