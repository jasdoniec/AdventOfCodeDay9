use std::fs::File;
use std::io::{self, BufRead, BufReader};
fn main() -> io::Result<()> {
    let file = File::open("input.txt")?;
    let reader = BufReader::new(file);

    let mut map: Vec<Vec<char>> = Vec::new();

    for line in reader.lines() {
        let line = line?;
        map.push(line.chars().collect());
    }

    Ok(())
}

fn modify(map: Vec<Vec<char>>) -> bool {
    let mut change = false;

    for i in 0..map.len() {
        for j in 0..map[i].len() {
            let mut u = false;
            let mut d = false;
            let mut l = false;
            let mut r = false;
            if i > 0 {
                let uc = map[i - 1][j];
                if uc == '7' || uc == 'F' || uc == '|' || uc == '.' {
                    u = true;
                }
            }
            if i < (map.len() - 2) {
                let dc = map[i + 1][j];
                if dc == 'J' || dc == 'L' || dc == '|' || dc == '.' {
                    d = true;
                }
            }
            if j > 0 {
                let lu = map[i][j - 1];
                if lu == 'L' || lu == 'F' || lu == '-' || lu == '.' {
                    u = true;
                }
            }
            if j < (map.len() - 2) {
                let ru = map[i][j + 1];

                if ru == 'J' || ru == '7' || ru == '-' || ru == '.' {
                    r = true;
                }
            }

            if !u && !d && l && r {
                map[i][j] = '-';
                change = true;
            } else if !l && !r && u && d {
                map[i][j] = '|';
                change = true;
            } else if d && r && !u && !l {
                map[i][j] = 'F';
                change = true;
            } else if d && l && !u && !r {
                map[i][j] = '7';
                change = true;
            } else if u && r && !d && !l {
                map[i][j] = 'L';
                change = true;
            } else if u && l && !d && !r {
                map[i][j] = 'J';
                change = true;
            }
        }
    }

    change
}
