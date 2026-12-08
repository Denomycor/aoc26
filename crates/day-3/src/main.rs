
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


fn in_grid(x: usize, y: usize, w: usize, h: usize) -> bool {
    x < w && y < h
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
                seek_squares(grid, w, h, x, y);
            }
        }
    }

    println!("Solution 1: {count}")
}


// fn seek_squares(grid: &Grid, w: usize, h: usize, x: usize, y: usize){
//     for
// }
