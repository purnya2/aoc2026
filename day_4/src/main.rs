use std::fs;

fn main() {
    let input: String =
        fs::read_to_string("input.txt").expect("Should have been able to read the file");

    let sum: usize = input
        .lines()
        .map(|line| -> usize { get_barcode_len(1, line) })
        .sum();
    println!("p1 : {}", sum);

    let p2_input: String = input.lines().collect();
    println!("p2 : {}", get_barcode_len(1, &p2_input));
}

fn get_barcode_len(window: usize, line: &str) -> usize {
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

            let (line_char, check_char) = (line_chars[pos], checker[j]);

            match (line_char, check_char) {
                (a, b) if is_color(a) && is_color(b) => {
                    if a != b {
                        return get_barcode_len(window + 1, line);
                    }
                }

                (a, '?' | '*') if is_color(a) => checker[j] = a,

                ('?', '?') => checker[j] = '*',

                (_, _) => continue,
            }
        }
    }
    if checker.iter().any(|c| *c == '?') {
        return get_barcode_len(window + 1, line);
    }
    window
}

fn is_color(c: char) -> bool {
    matches!(c, 'r' | 'o' | 'y' | 'g' | 'b' | 'v')
}
