use std::fs;

struct Corners {
    top_left: (usize, usize),
    top_right: (usize, usize),
    bottom_left: (usize, usize),
    bottom_right: (usize, usize),
}
impl Corners {
    fn from_tf(top_left: (usize, usize), step: usize) -> Corners {
        Corners {
            top_left,
            top_right: (top_left.0, top_left.1 + step),
            bottom_left: (top_left.0 + step, top_left.1),
            bottom_right: (top_left.0 + step, top_left.1 + step),
        }
    }
    fn is_bounded(&self, grid: &Vec<Vec<char>>) -> bool {
        let r = grid.iter().len();
        let c = grid[0].iter().len();
        if self.top_left.0 >= r
            || self.top_right.0 >= r
            || self.bottom_left.0 >= r
            || self.bottom_right.0 >= r
        {
            return false;
        }
        if self.top_left.1 >= c
            || self.top_right.1 >= c
            || self.bottom_left.1 >= c
            || self.bottom_right.1 >= c
        {
            return false;
        }
        true
    }
    fn is_square(&self, grid: &Vec<Vec<char>>) -> bool {
        let tree = '#';
        for &c in self.to_vec(grid).iter() {
            if c != tree {
                return false;
            }
        }
        true
    }
    fn to_vec(&self, grid: &Vec<Vec<char>>) -> Vec<char> {
        let top_left = grid[self.top_left.0][self.top_left.1];
        let top_right = grid[self.top_right.0][self.top_right.1];
        let bottom_left = grid[self.bottom_left.0][self.bottom_left.1];
        let bottom_right = grid[self.bottom_right.0][self.bottom_right.1];
        vec![top_left, top_right, bottom_left, bottom_right]
    }
}

fn count_squares(grid: &Vec<Vec<char>>) -> usize {
    let mut count = 0;
    for (i, row) in grid.iter().enumerate() {
        for (j, _el) in row.iter().enumerate() {
            let mut step = 1;
            while step < grid.iter().len() {
                let corners = Corners::from_tf((i, j), step);
                if corners.is_bounded(grid) && corners.is_square(grid) {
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

    let total = count_squares(&grid);
    println!("{:?}", total);
}
