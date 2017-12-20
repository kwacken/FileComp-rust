use std::fs::File;
use std::path::PathBuf;
use std::io::BufReader;
use std::io::BufRead;
use std::collections::HashMap;
pub type Edits = Vec<Edit>;


#[derive(Clone)]
pub enum Edit {
    Delete(usize),
    Insert(usize, usize),
}

pub enum DiffErr {
    FileOpen(PathBuf),
    NoResult,
    MaxSize,
}

struct SimpleStepRange(i64, i64, i64);  // start, end, and step

impl Iterator for SimpleStepRange {
    type Item = i64;

    #[inline]
    fn next(&mut self) -> Option<i64> {
        if self.0 < self.1 {
            let v = self.0;
            self.0 = v + self.2;
            Some(v)
        } else {
            None
        }
    }
}

use self::DiffErr::*;

const MAX_CHANGES: usize = 1000;

#[allow(dead_code)]
pub fn diff(f1: PathBuf, f2: PathBuf) -> Result<Edits, DiffErr> {

    let file1 = File::open(&f1).map_err(|_| FileOpen(f1))?;
    let file2 = File::open(&f2).map_err(|_| FileOpen(f2))?;

    let f1l: Vec<String> = BufReader::new(file1).lines().map(|l| l.unwrap()).collect();
    let f2l: Vec<String> = BufReader::new(file2).lines().map(|l| l.unwrap()).collect();

    // TODO Remove terrible hashmaps and make a custom wrapper for vec_deque
    let mut last_d: HashMap<i64,usize>   = HashMap::new();
    let mut script: HashMap<i64,Edits> = HashMap::new();

    let m: usize = f1l.len() as usize;
    let n: usize = f2l.len() as usize;
    let mut row: usize = 0;
    let mut col: usize = 0;

    // Go until they do not match for the first time
    while (f1l[row] == f2l[row]) && (row < m) && (row < n) {
        row += 1;
    }

    let mut lower: i64 = if row == m {  1 } else { -1 };
    let mut upper: i64 = if row == n { -1 } else {  1 };

    if lower > upper {
        return Ok(vec!());
    }

    last_d.insert(0,row);
    script.insert(0,vec!());

    for d in 1..MAX_CHANGES as i64 {
        for k in SimpleStepRange(lower,upper,2) {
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

            col = (row as i64 + k) as usize;

            // Slide down diagonal
            while (row < m) && (col < n) && (f1l[row] == f2l[col])  {
                row += 1;
                col += 1;
            }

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




#[cfg(test)]
mod tests {
    #[test]
    fn it_works() {
        let test1: String = "This works!".into();
        let test2: String = "This works!".into();
        assert!(test1 == test2);
    }
}
