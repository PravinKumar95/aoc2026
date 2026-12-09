use std::fs;

#[derive(Clone)]
struct Corners {
    c1: (i32, i32),
    c2: (i32, i32),
    c3: (i32, i32),
    c4: (i32, i32),
}

impl Corners {
    fn from_tf(top_left: (usize, usize), step: usize) -> Corners {
        Corners {
            c1: (top_left.0 as i32, top_left.1 as i32),
            c2: (top_left.0 as i32, top_left.1 as i32 + step as i32),
            c3: (
                top_left.0 as i32 + step as i32,
                top_left.1 as i32 + step as i32,
            ),
            c4: (top_left.0 as i32 + step as i32, top_left.1 as i32),
        }
    }
    fn from_center(center: (usize, usize), step: usize) -> Corners {
        let top_left = (center.0 as i32 - step as i32, center.1 as i32 - step as i32);
        let btm_left = (center.0 as i32 - step as i32, center.1 as i32 + step as i32);
        let top_right = (center.0 as i32 + step as i32, center.1 as i32 - step as i32);
        let btm_right = (center.0 as i32 + step as i32, center.1 as i32 + step as i32);

        Corners {
            c1: top_left,
            c2: btm_left,
            c3: top_right,
            c4: btm_right,
        }
    }
    fn is_bounded(&self, grid: &Vec<Vec<char>>) -> bool {
        let r = grid.iter().len() as i32;
        let c = grid[0].iter().len() as i32;
        if self.c1.0 >= r || self.c2.0 >= r || self.c3.0 >= r || self.c4.0 >= r {
            return false;
        }
        if self.c1.0 < 0 || self.c2.0 < 0 || self.c3.0 < 0 || self.c4.0 < 0 {
            return false;
        }
        if self.c1.1 >= c || self.c2.1 >= c || self.c3.1 >= c || self.c4.1 >= c {
            return false;
        }
        if self.c1.1 < 0 || self.c2.1 < 0 || self.c3.1 < 0 || self.c4.1 < 0 {
            return false;
        }
        true
    }
    fn is_square(&self, grid: &Vec<Vec<char>>) -> bool {
        let tree = '#';
        if !self.is_bounded(grid) {
            return false;
        }
        for &c in self.to_vec(grid).iter() {
            if c != tree {
                return false;
            }
        }
        true
    }
    fn to_vec(&self, grid: &Vec<Vec<char>>) -> Vec<char> {
        let top_left = grid[self.c1.0 as usize][self.c1.1 as usize];
        let top_right = grid[self.c2.0 as usize][self.c2.1 as usize];
        let bottom_left = grid[self.c3.0 as usize][self.c3.1 as usize];
        let bottom_right = grid[self.c4.0 as usize][self.c4.1 as usize];
        vec![top_left, top_right, bottom_left, bottom_right]
    }
    fn side_length(&self) -> usize {
        (self.c2.1 - self.c1.1) as usize
    }
    fn rotate(&self) -> Corners {
        let r_c1 = (self.c1.0, self.c1.1 + 1);
        let r_c2 = (self.c2.0 + 1, self.c2.1);
        let r_c3 = (self.c3.0, self.c3.1 - 1);
        let r_c4 = (self.c4.0 - 1, self.c4.1);
        Corners {
            c1: r_c1,
            c2: r_c2,
            c3: r_c3,
            c4: r_c4,
        }
    }
}
fn count_rotations(grid: &Vec<Vec<char>>, corners: &Corners) -> usize {
    let mut count = 0;
    let rotations = corners.side_length();
    if rotations <= 1 {
        return count;
    }
    let mut start = 1;
    let mut cur_corners: Corners = corners.clone();
    while start < rotations {
        cur_corners = cur_corners.rotate();
        if cur_corners.is_square(grid) {
            count += 1;
        }
        start += 1;
    }
    count
}
fn count_squares(grid: &Vec<Vec<char>>, count_rotated: bool) -> usize {
    let mut count = 0;
    for (i, row) in grid.iter().enumerate() {
        for (j, _el) in row.iter().enumerate() {
            let mut step = 1;
            while step < grid.iter().len() {
                let corners = Corners::from_tf((i, j), step);
                if count_rotated {
                    count += count_rotations(grid, &corners);
                }
                if corners.is_square(grid) {
                    count += 1;
                }
                step += 1;
            }
        }
    }
    count
}

pub fn run() {
    let input = fs::read_to_string("src/inputs/day3.txt").unwrap();
    let grid: Vec<Vec<char>> = input
        .lines()
        .map(|line| line.chars().filter(|&c| c != ' ').collect::<Vec<char>>())
        .collect();

    let total_squares = count_squares(&grid, true);
    println!("No squares: {:?}", total_squares);
}
