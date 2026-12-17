use std::ops::{Index, IndexMut};

pub fn foo() {}


#[derive(Debug, Clone, Eq, PartialEq)]
pub struct Grid<T> {
    width: usize,
    height: usize,
    data: Vec<T>,
}


impl<T> Grid<T> {
    pub fn new(width: usize, height: usize, value: T) -> Self
    where 
        T: Clone
    {
        Self{width, height, data: vec![value; width * height]}
    }

    #[inline]
    pub fn is_valid_coords(&self, x: usize, y: usize) -> bool {
        x < self.width && y < self.height
    }

    #[inline]
    pub fn is_valid_coordsi(&self, x: i32, y: i32) -> bool {
        x > 0 &&
        y > 0 &&
        (x as usize) < self.width &&
        (y as usize) < self.height
    }

    fn idx(&self, x: usize, y: usize) -> Option<usize> {
        match self.is_valid_coords(x, y) {
            true => Some(y*self.width + x),
            false => None,
        }
    }

    fn idxi(&self, x: i32, y: i32) -> Option<usize> {
        match self.is_valid_coordsi(x, y) {
            true => Some(y as usize *self.width + x as usize),
            false => None,
        }
    }

    pub fn get(&self, x: usize, y: usize) -> Option<&T> {
        let idx = self.idx(x, y)?;
        Some(&self.data[idx])
    }

    pub fn geti(&self, x: i32, y: i32) -> Option<&T> {
        let idx = self.idxi(x, y)?;
        Some(&self.data[idx])
    }

    pub fn get_mut(&mut self, x: usize, y: usize) -> Option<&mut T> {
        let idx = self.idx(x, y)?;
        Some(&mut self.data[idx])
    }

    pub fn geti_mut(&mut self, x: i32, y: i32) -> Option<&mut T> {
        let idx = self.idxi(x, y)?;
        Some(&mut self.data[idx])
    }

    pub fn set(&mut self, x: usize, y: usize, value: T) -> Result<(), T> {
        match self.idx(x,y){
            Some(v) => {
                self.data[v] = value;
                Ok(())
            }
            None => Err(value),
        }
    }

    #[inline]
    pub const fn width(&self) -> usize{
        self.width
    }

    #[inline]
    pub const fn height(&self) -> usize{
        self.height
    }

    #[inline]
    pub fn neighboors(&self, x: usize, y: usize) -> [(i32, i32); 4] {
        let (x,y) = (x as i32, y as i32);
        [(x, y-1), (x+1, y), (x, y+1), (x-1, y)]
    } 

}


impl<T> IndexMut<(usize, usize)> for Grid<T> {
    fn index_mut(&mut self, (x,y): (usize, usize)) -> &mut Self::Output {
        assert!(
            x < self.width && y < self.height,
            "index out of bounds: grid size is ({}, {}), got ({}, {})",
            self.width,
            self.height,
            x,
            y
        );
        &mut self.data[y * self.width + x]
    }

}

impl<T> Index<(usize, usize)> for Grid<T> {
    type Output = T;

    fn index(&self, (x,y): (usize, usize)) -> &Self::Output {
        assert!(
            x < self.width && y < self.height,
            "index out of bounds: grid size is ({}, {}), got ({}, {})",
            self.width,
            self.height,
            x,
            y
        );
        &self.data[y * self.width + x]
    }

}

