use std::fs;
use std::hash::Hash;

struct TreeMap {
    map: Vec<Vec<char>>,
    side_len: usize,
}

impl TreeMap {
    fn new(str: String) -> Self {
        let mut input_chars: std::str::Chars<'_> = str.chars();
        let side_len = input_chars.position(|c| c == '\n').unwrap();

        let mut map: Vec<Vec<char>> = Vec::new();

        for line in str.lines() {
            let mut line_vec: Vec<char> = Vec::new();
            for c in line.chars() {
                line_vec.push(c);
            }
            map.push(line_vec);
        }

        Self { map, side_len }
    }

    fn get_char(&self, x: usize, y: usize) -> Option<&char> {
        match self.map.get(y) {
            Some(line) => match line.get(x) {
                Some(res) => Some(res),
                None => None,
            },
            None => None,
        }
    }

    fn get_squares(&self) -> usize {
        self.map
            .iter()
            .enumerate()
            .filter(|(y_idx, _)| *y_idx < (self.side_len) - 1)
            .map(|(y_idx, line)| -> usize {
                line.iter()
                    .enumerate()
                    .filter(|(x_idx, c)| **c == '#' && *x_idx < (self.side_len) - 1)
                    .map(|(x_idx, _)| -> usize {
                        line.iter()
                            .enumerate()
                            .skip(x_idx + 1)
                            .filter(|(neigh_x_idx, c)| {
                                let dist = *neigh_x_idx - x_idx;
                                let y2_idx = y_idx + dist;
                                y2_idx < self.side_len
                                    && *self.get_char(*neigh_x_idx, y2_idx).unwrap() == '#'
                                    && *self.get_char(x_idx, y2_idx).unwrap() == '#'
                                    && **c == '#'
                            })
                            .count()
                    })
                    .sum()
            })
            .sum()
    }

    fn get_rot_squares(&self) -> usize {
        let t: usize = self
            .map
            .iter()
            .enumerate()
            .filter(|(y_idx, _)| *y_idx < (self.side_len) - 1)
            .map(|(y_idx, line)| -> usize {
                line.iter()
                    .enumerate()
                    .filter(|(x_idx, c)| -> bool { **c == '#' && *x_idx < (self.side_len) - 1 })
                    .map(|(x_idx, _)| -> usize {
                        // this gathers all of the candidates
                        self.map
                            .iter()
                            .enumerate()
                            .skip(y_idx + 1)
                            .map(|(neigh_y, neigh_line)| -> usize {
                                neigh_line
                                    .iter()
                                    .enumerate()
                                    .skip(x_idx + 1)
                                    .filter(|(_, c)| **c == '#')
                                    .filter(|(neigh_x, _)| {
                                        let p1 = (x_idx as i64, y_idx as i64);
                                        let p2 = (*neigh_x as i64, neigh_y as i64);
                                        let diff = (p2.0 - p1.0, p2.1 - p1.1);

                                        let p3 = (p2.0 - diff.1, p2.1 + diff.0);
                                        let p4 = (p3.0 - diff.0, p3.1 - diff.1);

                                        let points = [p1, p2, p3, p4];

                                        if !points.iter().all(|&(x, y)| self.is_in_bounds_i64(x, y))
                                        {
                                            return false;
                                        }

                                        points
                                            .iter()
                                            .map(|&(x, y)| self.get_char(x as usize, y as usize))
                                            .all(|c| c == Some(&'#'))
                                    })
                                    .count()
                            })
                            .sum()
                    })
                    .sum()
            })
            .sum();

        t
    }

    fn is_in_bounds_i64(&self, x: i64, y: i64) -> bool {
        x >= 0 && y >= 0 && (x as usize) < self.side_len && (y as usize) < self.side_len
    }
}

fn main() {
    let input: String =
        fs::read_to_string("input.txt").expect("Should have been able to read the file");

    let treemap = TreeMap::new(input);

    println!("p1 : {:?}", treemap.get_squares());

    println!(
        "p2 : {:?}",
        treemap.get_squares() + treemap.get_rot_squares()
    );
}
