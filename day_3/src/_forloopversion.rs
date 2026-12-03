use std::fs;

struct TreeMap {
    map: Vec<Vec<char>>,
    rows: usize,
    cols: usize,
}

impl TreeMap {
    fn new(str: String) -> Self {
        let mut input_chars = str.chars();
        let input_length = str.len();
        let cols = input_chars.position(|c| c == '\n').unwrap();
        let rows = input_length / cols - 1;

        let mut map: Vec<Vec<char>> = Vec::new();

        for line in str.lines() {
            let mut line_vec: Vec<char> = Vec::new();
            for c in line.chars() {
                line_vec.push(c);
            }
            map.push(line_vec);
        }

        Self { map, rows, cols }
    }

    fn get_char(&self, x: usize, y: usize) -> &char {
        match self.map.get(y) {
            Some(line) => match line.get(x) {
                Some(res) => res,
                None => panic!("Error, trying to access {} {}, problem in x", x, y),
            },
            None => panic!("Error, trying to access {} {}, problem in y", x, y),
        }
    }

    fn get_squares(&self) -> usize {
        let mut acc = 0;

        for y_idx in 0..self.cols {
            for x_idx in 0..self.rows {
                // skip if in the last position or is not a tree
                if x_idx == self.cols - 1
                    || y_idx == self.rows - 1
                    || *self.get_char(x_idx, y_idx) != '#'
                {
                    continue;
                }

                let p1 = (x_idx, y_idx);

                //candidates
                let mut p2s: Vec<(usize, usize)> = Vec::new();

                for seek_x in (p1.0 + 1)..self.cols {
                    if *self.get_char(seek_x, p1.1) == '#' {
                        p2s.push((seek_x, p1.1));
                    }
                }
                for p2 in &p2s {
                    let len = p2.0 - p1.0;

                    // bound check
                    if (p1.0 + len >= self.cols || p1.1 + len >= self.rows) {
                        continue;
                    }

                    let p3 = (p2.0, p2.1 + len);
                    let p4 = (p1.0, p1.1 + len);

                    let p1_char = self.get_char(p1.0, p1.1);
                    let p2_char = self.get_char(p2.0, p2.1);
                    let p3_char = self.get_char(p3.0, p3.1);
                    let p4_char = self.get_char(p4.0, p4.1);

                    if p1_char == p2_char && p2_char == p3_char && p3_char == p4_char {
                        acc += 1;
                    }
                }
            }
        }
        acc
    }

    fn get_rot_squares(&self, x: usize, y: usize) -> usize {
        let mut acc = 0;

        for y_idx in 0..self.cols {
            for x_idx in 0..self.rows {
                // skip if in the last position or is not a tree
                if x_idx == self.cols - 1
                    || y_idx == self.rows - 1
                    || *self.get_char(x_idx, y_idx) != '#'
                {
                    continue;
                }

                let p1 = (x_idx as i32, y_idx as i32);

                //candidates
                let mut p2s: Vec<(i32, i32)> = Vec::new();

                for seek_x in (x_idx + 1)..self.cols {
                    for seek_y in (y_idx + 1)..self.rows {
                        if *self.get_char(seek_x, seek_y) == '#' {
                            p2s.push((seek_x as i32, seek_y as i32));
                        }
                    }
                }

                // check for each candidate

                for p2 in &p2s {
                    let diff = (p2.0 - p1.0, p2.1 - p1.1);

                    let p3 = (p2.0 - diff.1, p2.1 + diff.0);
                    let p4 = (p3.0 - diff.0, p3.1 - diff.1);

                    // bound check
                    if (!self.is_in_bounds(p3.0, p3.1) || !self.is_in_bounds(p4.0, p4.1)) {
                        continue;
                    }

                    let p1_char = self.get_char(p1.0 as usize, p1.1 as usize);
                    let p2_char = self.get_char(p2.0 as usize, p2.1 as usize);
                    let p3_char = self.get_char(p3.0 as usize, p3.1 as usize);
                    let p4_char = self.get_char(p4.0 as usize, p4.1 as usize);

                    if p1_char == p2_char && p2_char == p3_char && p3_char == p4_char {
                        acc += 1;
                    }
                }
            }
        }
        acc
    }

    fn is_in_bounds(&self, x: i32, y: i32) -> bool {
        y < self.rows as i32 && x < self.cols as i32 && y >= 0 && x >= 0
    }
}

fn main() {
    let input: String =
        fs::read_to_string("input.txt").expect("Should have been able to read the file");

    //build map

    let treemap = TreeMap::new(input);

    println!("{:?}", treemap.map);
    println!(
        "{:?}",
        treemap.get_rot_squares(0, 0) + treemap.get_squares()
    );
}
