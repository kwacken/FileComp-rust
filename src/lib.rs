use std::fs::File;
use std::path::PathBuf;
use std::io::BufReader;
use std::io::BufRead;
use std::collections::HashMap;
pub type Edits = Vec<Edit>;


#[derive(Clone, Debug, PartialEq)]
pub enum Edit {
    Delete(usize),
    Insert(usize, usize),
}

#[derive(Debug)]
pub enum DiffErr {
    FileOpen(PathBuf),
    FileRead(PathBuf),
    NoResult,
    MaxSize,
}

// Thank you, Stackoverflow!
struct InclStepRange(i64, i64, i64);  // start, end, and step

impl Iterator for InclStepRange {
    type Item = i64;

    #[inline]
    fn next(&mut self) -> Option<i64> {
        if self.0 <= self.1 {
            let v = self.0;
            self.0 = v + self.2;
            Some(v)
        } else {
            None
        }
    }
}

use self::DiffErr::*;

pub const MAX_CHANGES: usize = 1000;

fn read_lines(path: &PathBuf) -> Result<Vec<String>, DiffErr> {
    let file = File::open(path).map_err(|_| FileOpen(path.clone()))?;
    BufReader::new(file)
        .lines()
        .collect::<Result<_, _>>()
        .map_err(|_| FileRead(path.clone()))
}

pub fn diff(f1: &PathBuf, f2: &PathBuf) -> Result<Edits, DiffErr> {
    let f1l = read_lines(f1)?;
    let f2l = read_lines(f2)?;
    diff_lines(&f1l, &f2l)
}

pub fn diff_lines<T: PartialEq>(f1l: &[T], f2l: &[T]) -> Result<Edits, DiffErr> {

    // TODO Remove terrible hashmaps and make a custom wrapper for vec_deque
    let mut last_d: HashMap<i64,usize>   = HashMap::new();
    let mut script: HashMap<i64,Edits> = HashMap::new();

    let m: usize = f1l.len();
    let n: usize = f2l.len();
    let mut row: usize = 0;

    // Go until they do not match for the first time
    while (row < m) && (row < n) && (f1l[row] == f2l[row]) {
        row += 1;
    }

    let mut lower: i64 = if row == m {  1 } else { -1 };
    let mut upper: i64 = if row == n { -1 } else {  1 };

    if lower > upper {
        return Ok(vec!());
    }

    last_d.insert(0,row);
    script.insert(0,vec!());

    for d in 1..=MAX_CHANGES as i64 {
        for k in InclStepRange(lower,upper,2) {
            // Locate the last d on diagonal k
            if (k == -d) || (!(k == d)
                            && (last_d.get(&(k+1)).expect("Out of bounds during loop!")
                               >=
                               last_d.get(&(k-1)).expect("Out of bounds during loop!"))) {

                // Moving down

                row = last_d.get(&(k+1)).unwrap() + 1;
                let mut new_script: Edits = script.get(&(k+1)).expect("Could not find script during loop!").clone();
                new_script.push(Edit::Delete(row));
                script.insert(k, new_script);
            }
            else {
                // Moving right

                row = last_d.get(&(k-1)).expect("Could not find script during loop!").clone();
                let mut new_script: Edits = script.get(&(k-1)).expect("Could not find script during loop!").clone();
                new_script.push(Edit::Insert((row as i64 + k) as usize,row));
                script.insert(k, new_script);
            }

            let mut col = (row as i64 + k) as usize;

            // Slide down diagonal
            while (row < m) && (col < n) && (f1l[row] == f2l[col])  {
                row += 1;
                col += 1;
            }

            last_d.insert(k, row);

            if (row == m) && (col == n) {
                return script.get(&k).map(|s| s.clone()).ok_or(NoResult);
            }

            if row == m {
                lower = k + 2;
            }

            if col == n {
                upper = k - 2;
            }
        }

        lower -= 1;
        upper += 1;
    }


    Err(DiffErr::MaxSize)
}


pub fn print_diff(e: &Edits) {
    for s in e {
        match s {
            &Edit::Insert(i,j) => println!("Insert line {} at {}", i ,j),
            &Edit::Delete(i) => println!("Delete line {}", i),
        }
    }
}


