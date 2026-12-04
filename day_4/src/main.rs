use std::fs;

fn main() {
    let input: String =
        fs::read_to_string("input.txt").expect("Should have been able to read the file");

    let res: usize = input
        .lines()
        .map(|line| -> usize { check_barcodes(1, line) })
        .sum();

    let concat_input: String = input.lines().collect();
    println!("p1 : {}", res);
    println!("p2 : {}", check_barcodes(1, &concat_input));
}

fn check_barcodes(window: usize, line: &str) -> usize {
    if window > line.len() {
        return line.len();
    }
    let line_chars: Vec<char> = line.chars().collect();

    let mut checker: Vec<char> = vec!['?'; window];

    for i in 0..(line.len() / window) + 1 {
        for j in 0..window {
            let pos = j + i * window;
            if pos >= line.len() {
                continue;
            }

            match line_chars[pos] {
                'r' | 'o' | 'y' | 'g' | 'b' | 'v' => match checker[j] {
                    'r' | 'o' | 'y' | 'g' | 'b' | 'v' => {
                        if line_chars[pos] != checker[j] {
                            return check_barcodes(window + 1, line);
                        }
                    }
                    '?' | '*' => checker[j] = line_chars[pos],
                    _ => panic!("invalid character detected {}", checker[j]),
                },

                '?' => match checker[j] {
                    'r' | 'o' | 'y' | 'g' | 'b' | 'v' | '*' => continue,
                    '?' => checker[j] = '*',
                    _ => panic!("invalid character detected {}", checker[j]),
                },
                _ => panic!("invalid character detected {}", line_chars[pos]),
            }
        }
    }

    if checker.iter().any(|c| *c == '?') {
        return check_barcodes(window + 1, line);
    }

    window
}
