use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufRead, BufReader};
fn main() -> io::Result<()> {
    let times = HashMap::from([
        ('|', 2_i64),
        ('-', 3),
        ('F', 5),
        ('7', 7),
        ('L', 11),
        ('J', 13),
        ('.', 0),
        ('#', 0),
    ]);

    let file = File::open("input.txt")?;
    let reader = BufReader::new(file);

    let mut map: Vec<Vec<char>> = Vec::new();

    for line in reader.lines() {
        let line = line?;
        map.push(line.chars().collect());
    }
    //print(&map);
    while modify(&mut map) {}

    search(&mut map, (0, 0), (0, 0), (0, 0));

    print(&map);

    let out = count(&map, &times);

    println!("");

    println!("{out}");

    Ok(())
}

fn print(map: &Vec<Vec<char>>) {
    for v in map {
        for c in v {
            print!("{c}");
        }
        println!("");
    }
}

fn count(map: &Vec<Vec<char>>, times: &HashMap<char, i64>) -> i64 {
    let mut out = 0_i64;

    for i in 0..map.len() {
        for j in 0..map[i].len() {
            out += ((1 + i + 1000 * j) as i64) * times.get(&map[i][j]).unwrap();
        }
    }

    out
}

fn modify(map: &mut Vec<Vec<char>>) -> bool {
    let mut change = false;

    for i in 0..map.len() {
        for j in 0..map[i].len() {
            if map[i][j] != '.' {
                continue;
            }

            let mut u = 0_u8;
            let mut d = 0_u8;
            let mut l = 0_u8;
            let mut r = 0_u8;
            if i > 0 {
                let uc = map[i - 1][j];
                if uc == '7' || uc == 'F' || uc == '|' {
                    u = 1;
                }
                if uc == '.' {
                    u = 2;
                }
            }
            if i < (map.len() - 1) {
                let dc = map[i + 1][j];
                if dc == 'J' || dc == 'L' || dc == '|' {
                    d = 1;
                }
                if dc == '.' {
                    d = 2;
                }
            }
            if j > 0 {
                let lu = map[i][j - 1];
                if lu == 'L' || lu == 'F' || lu == '-' {
                    l = 1;
                }
                if lu == '.' {
                    l = 2;
                }
            }
            if j < (map[i].len() - 1) {
                let ru = map[i][j + 1];

                if ru == 'J' || ru == '7' || ru == '-' {
                    r = 1;
                }
                if ru == '.' {
                    r = 2;
                }
            }
            if u == d && u == 1 {
                map[i][j] = '|';
                change = true;
            } else if l == r && r == 1 {
                map[i][j] = '-';
                change = true;
            } else if u == r && r == 1 {
                map[i][j] = 'L';
                change = true;
            } else if u == l && l == 1 {
                map[i][j] = 'J';
                change = true;
            } else if d == r && r == 1 {
                map[i][j] = 'F';
                change = true;
            } else if d == l && l == 1 {
                map[i][j] = '7';
                change = true;
            } else if u == 0 && d == 0 && l != 0 && r != 0 {
                map[i][j] = '-';
                change = true;
            } else if l == 0 && r == 0 && u != 0 && d != 0 {
                map[i][j] = '|';
                change = true;
            } else if d != 0 && r != 0 && u == 0 && l == 0 {
                map[i][j] = 'F';
                change = true;
            } else if d != 0 && l != 0 && u == 0 && r == 0 {
                map[i][j] = '7';
                change = true;
            } else if u != 0 && r != 0 && d == 0 && l == 0 {
                map[i][j] = 'L';
                change = true;
            } else if u != 0 && l != 0 && d == 0 && r == 0 {
                map[i][j] = 'J';
                change = true;
            }
        }
    }

    //println!("{}",change);

    change
}

fn possible_mov(map: &Vec<Vec<char>>, currPos: (usize, usize)) -> Vec<(usize, usize)> {
    let curr = map[currPos.0][currPos.1];

    let mut options = Vec::new();
    if curr == '|' {
        options.push((currPos.0 + 1, currPos.1));
        options.push((currPos.0 - 1, currPos.1));
    } else if curr == '-' {
        options.push((currPos.0, currPos.1 + 1));
        options.push((currPos.0, currPos.1 - 1));
    } else if curr == 'J' {
        options.push((currPos.0 - 1, currPos.1));
        options.push((currPos.0, currPos.1 - 1));
    } else if curr == 'L' {
        options.push((currPos.0 - 1, currPos.1));
        options.push((currPos.0, currPos.1 + 1));
    } else if curr == 'F' {
        options.push((currPos.0 + 1, currPos.1));
        options.push((currPos.0, currPos.1 + 1));
    } else if curr == '7' {
        options.push((currPos.0 + 1, currPos.1));
        options.push((currPos.0, currPos.1 - 1));
    }

    options
}

fn is_full(map: &Vec<Vec<char>>) -> bool {
    for v in map {
        for c in v {
            if *c == '.' {
                return false;
            }
        }
    }

    true
}

fn search(
    map: &mut Vec<Vec<char>>,
    stack: &mut Vec<(usize,usize, Vec<char>, bool)>,
    currPos: (usize, usize),
) -> (usize, usize) {
    let prevMov = stack[stack.len()-1];

    let prevPos = (prevMov.0, prevMov.1);

    let curr = map[currPos.0][currPos.1];

    if curr != '.' {
        let opt = possible_mov(map, currPos);
        if opt[0] == prevPos {
            stack.push((currPos.0, currPos.1, Vec::new(), false));
            return opt[1];
        } else {
            stack.push((currPos.0, currPos.1, Vec::new(), false));
            return opt[0];
        }
    }

    let i = currPos.0;
    let j = currPos.1;
    let mut options: Vec<char> = Vec::new();

    let mut u = 0_u8;
    let mut d = 0_u8;
    let mut l = 0_u8;
    let mut r = 0_u8;
    if i > 0 {
        let uc = map[i - 1][j];
        if uc == '7' || uc == 'F' || uc == '|' {
            u = 1;
        }
        if uc == '.' {
            u = 2;
        }
    }
    if i < (map.len() - 1) {
        let dc = map[i + 1][j];
        if dc == 'J' || dc == 'L' || dc == '|' {
            d = 1;
        }
        if dc == '.' {
            d = 2;
        }
    }
    if j > 0 {
        let lu = map[i][j - 1];
        if lu == 'L' || lu == 'F' || lu == '-' {
            l = 1;
        }
        if lu == '.' {
            l = 2;
        }
    }
    if j < (map[i].len() - 1) {
        let ru = map[i][j + 1];

        if ru == 'J' || ru == '7' || ru == '-' {
            r = 1;
        }
        if ru == '.' {
            r = 2;
        }
    }

    let mut count = 0;
    if r == 1 {
        count += 1;
    }
    if l == 1 {
        count += 1;
    }
    if d == 1 {
        count += 1;
    }
    if u == 1 {
        count += 1;
    }

    if count > 2 {
        return false;
    }
    if currPos == (4_usize, 3_usize) {
        println!("l:{l}, r:{r}, d:{d}, u:{u}");
    }
    if r == 1 {
        if u == 1 {
            map[i][j] = 'L';
            let opt = possible_mov(map, currPos);
            let good = if opt[0] == prevPos {
                search(map, opt[1], currPos, startPos)
            } else {
                search(map, opt[0], currPos, startPos)
            };
            if !good {
                map[i][j] = '.';
            }
            return good;
        } else if d == 1 {
            map[i][j] = 'F';
            let opt = possible_mov(map, currPos);
            let good = if opt[0] == prevPos {
                search(map, opt[1], currPos, startPos)
            } else {
                search(map, opt[0], currPos, startPos)
            };
            if !good {
                map[i][j] = '.';
            }
            return good;
        } else if l == 1 {
            map[i][j] = '-';
            let opt = possible_mov(map, currPos);
            let good = if opt[0] == prevPos {
                search(map, opt[1], currPos, startPos)
            } else {
                search(map, opt[0], currPos, startPos)
            };
            if !good {
                map[i][j] = '.';
            }
            return good;
        }
        if u == 2 {
            options.push('L')
        }
        if d == 2 {
            options.push('F');
        }
        if l == 2 {
            options.push('-');
        }
        for o in &options {
            map[i][j] = *o;
            let opt = possible_mov(map, currPos);
            let good = if opt[0] == prevPos {
                search(map, opt[1], currPos, startPos)
            } else {
                search(map, opt[0], currPos, startPos)
            };
            if good {
                return true;
            }
            map[i][j] = '.';
        }
    }

    if u == 1 {
        if d == 1 {
            map[i][j] = '|';
            let opt = possible_mov(map, currPos);
            let good = if opt[0] == prevPos {
                search(map, opt[1], currPos, startPos)
            } else {
                search(map, opt[0], currPos, startPos)
            };
            if !good {
                map[i][j] = '.';
            }
            return good;
        }
        if l == 1 {
            map[i][j] = 'J';
            let opt = possible_mov(map, currPos);
            let good = if opt[0] == prevPos {
                search(map, opt[1], currPos, startPos)
            } else {
                search(map, opt[0], currPos, startPos)
            };
            if !good {
                map[i][j] = '.';
            }
            return good;
        }
        if d == 2 {
            options.push('|');
        }
        if l == 2 {
            options.push('J');
        }
        if r == 2 {
            options.push('L');
        }
        for o in &options {
            map[i][j] = *o;
            let opt = possible_mov(map, currPos);
            let good = if opt[0] == prevPos {
                search(map, opt[1], currPos, startPos)
            } else {
                search(map, opt[0], currPos, startPos)
            };
            if good {
                return true;
            }
            map[i][j] = '.';
        }
    }

    if l == 1 {
        if d == 1 {
            map[i][j] = '7';
            let opt = possible_mov(map, currPos);
            let good = if opt[0] == prevPos {
                search(map, opt[1], currPos, startPos)
            } else {
                search(map, opt[0], currPos, startPos)
            };
            if !good {
                map[i][j] = '.';
            }
            return good;
        }

        if d == 2 {
            options.push('7');
        }
        if r == 2 {
            options.push('-');
        }
        if u == 2 {
            options.push('J');
        }
        for o in &options {
            map[i][j] = *o;
            let opt = possible_mov(map, currPos);
            let good = if opt[0] == prevPos {
                search(map, opt[1], currPos, startPos)
            } else {
                search(map, opt[0], currPos, startPos)
            };
            if good {
                return true;
            }
            map[i][j] = '.';
        }
    }

    if d == 1 {
        if u == 2 {
            options.push('|');
        }
        if l == 2 {
            options.push('7');
        }
        if r == 2 {
            options.push('F');
        }
        for o in &options {
            map[i][j] = *o;
            let opt = possible_mov(map, currPos);
            let good = if opt[0] == prevPos {
                search(map, opt[1], currPos, startPos)
            } else {
                search(map, opt[0], currPos, startPos)
            };
            if good {
                return true;
            }
            map[i][j] = '.';
        }
    }

    false
}
