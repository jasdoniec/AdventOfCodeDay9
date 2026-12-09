use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::collections::HashMap;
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
    while modify(&mut map){
       //print(&map);
    }

    //print(&map);

    let out = count(&map, &times);

    println!("");

    println!("{out}");

    Ok(())
}

fn print(map: &Vec<Vec<char>>){
    println!("");
    for v in map{
        for c in v{
            print!("{c}");
        }
        println!("");
    }
}

fn count (map: &Vec<Vec<char>>, times: &HashMap<char, i64>) -> i64{
    let mut out = 0_i64;

    for i in 0..map.len(){
        for j in 0..map[i].len(){
            out += ((1 + i + 1000*j) as i64)*times.get(&map[i][j]).unwrap();
        }
    }

    out
}

fn modify(map: &mut Vec<Vec<char>>) -> bool {
    let mut change = false;

    for i in 0..map.len() {
        for j in 0..map[i].len() {

            if map[i][j] != '.'{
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
                if uc == '.'{
                    u = 2;
                }
            }
            if i < (map.len() - 1) {
                let dc = map[i + 1][j];
                if dc == 'J' || dc == 'L' || dc == '|' {
                    d = 1;
                }
                if dc == '.'{
                    d = 2;
                }
            }
            if j > 0 {
                let lu = map[i][j - 1];
                if lu == 'L' || lu == 'F' || lu == '-' {
                    l = 1;
                }
                if lu == '.'{
                    l = 2;
                }
            }
            if j < (map[i].len() - 1) {
                let ru = map[i][j + 1];

                if ru == 'J' || ru == '7' || ru == '-' {
                    r = 1;
                }
                if ru == '.'{
                    r = 2;
                }
            }
            if u == d && u == 1{
                map[i][j] = '|';
                change = true;
            }
            else if l == r && r == 1{
                map[i][j] = '-';
                change = true;
            }
            else if u == r && r == 1{
                map[i][j] = 'L';
                change = true;
            }
            else if u == l && l == 1{
                map[i][j] = 'J';
                change = true;
            }
            else if d == r && r == 1{
                map[i][j] = 'F';
                change = true;
            }
            else if d == l && l == 1{
                map[i][j] = '7';
                change = true;
            }
            else if u == 0 && d == 0 && l != 0 && r != 0 {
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
