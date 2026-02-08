use core::panic;
use std::fs::File;
use std::io::{BufRead, BufReader};

struct Coordinate {
    x: usize,
    y: usize,
}

impl Coordinate {
    fn from(tuple: (i16, i16)) -> Result<Coordinate, ()> {
        if tuple.0 < 0 || tuple.1 < 0 {
            Result::Err(())
        } else {
            Result::Ok(Coordinate {
                x: tuple.0 as usize,
                y: tuple.1 as usize,
            })
        }
    }
}

struct Grid {
    rows: Vec<Vec<char>>,
}

impl Grid {
    fn from_file(input_path: &str) -> Grid {
        let mut grid = Grid { rows: Vec::new() };
        let input = File::open(input_path).expect("Expects input file.");
        let reader = BufReader::new(input);
        for line in reader.lines() {
            let mut row: Vec<char> = Vec::new();
            for c in line.expect("expected line").chars() {
                row.push(c);
            }
            grid.rows.push(row);
        }
        grid
    }

    fn contains_paper_roll(&self, coordinate: &Coordinate) -> Result<bool, i32> {
        let row = self.rows.get(coordinate.y).ok_or_else(|| 0)?;
        let position = row.get(coordinate.x).ok_or_else(|| 0)?;
        match position {
            '@' => Result::Ok(true),
            '.' => Result::Ok(false),
            _ => panic!("only two signs are acceptable"),
        }
    }

    fn how_many_adjacent_paper_rolls(&self, coordinate: &Coordinate) -> u8 {
        let coordinates = [
            Coordinate::from((coordinate.x as i16 - 1, coordinate.y as i16 - 1)),
            Coordinate::from((coordinate.x as i16, coordinate.y as i16 - 1)),
            Coordinate::from((coordinate.x as i16 + 1, coordinate.y as i16 - 1)),
            Coordinate::from((coordinate.x as i16 - 1, coordinate.y as i16 + 1)),
            Coordinate::from((coordinate.x as i16, coordinate.y as i16 + 1)),
            Coordinate::from((coordinate.x as i16 + 1, coordinate.y as i16 + 1)),
            Coordinate::from((coordinate.x as i16 - 1, coordinate.y as i16)),
            Coordinate::from((coordinate.x as i16 + 1, coordinate.y as i16)),
        ];

        let mut adjacent_paper_rolls_count: u8 = 0;
        for coordinate in coordinates.iter() {
            let contains = match coordinate {
                // TODO check out more preferred options
                Ok(c) => self.contains_paper_roll(&c).unwrap_or(false),
                Err(_) => false,
            };
            if contains {
                adjacent_paper_rolls_count += 1;
            }
        }
        adjacent_paper_rolls_count
    }

    fn remove_paper_roll(&mut self, coordinate: &Coordinate) {
        let row = self
            .rows
            .get_mut(coordinate.y)
            .expect("went out of bound when updating rolls grid!");
        if let Some(x) = row.get_mut(coordinate.x) {
            *x = '.';
        } else {
            panic!("went out of bound when updating rolls grid!");
        }
    }

    fn get_grid_size(&self) -> (usize, usize) {
        (self.rows.get(0).unwrap().len(), self.rows.len())
    }

    fn move_paper_rolls(&mut self, dry_run: bool) -> u32 {
        let (x_dim, y_dim) = self.get_grid_size();
        let mut moved_paper_rolls_count: u32 = 0;
        for y in 0..y_dim {
            for x in 0..x_dim {
                let coordinate = Coordinate { x, y };
                if self.contains_paper_roll(&coordinate).unwrap_or(false)
                    && self.how_many_adjacent_paper_rolls(&coordinate) < 4
                {
                    moved_paper_rolls_count += 1;
                    if dry_run == false {
                        self.remove_paper_roll(&coordinate);
                    }
                }
            }
        }
        moved_paper_rolls_count
    }

    fn move_paper_rolls_all(&mut self) -> u32 {
        let mut moved_paper_rolls_count_total = 0;
        loop {
            let moved_paper_rolls_count = self.move_paper_rolls(false);
            if moved_paper_rolls_count == 0 {
                break;
            }
            moved_paper_rolls_count_total += moved_paper_rolls_count;
        }
        moved_paper_rolls_count_total
    }

    fn print(&self) {
        for row in self.rows.iter() {
            dbg!(row);
        }
    }
}

fn main() {
    let mut grid = Grid::from_file("input2");
    let how_many = grid.move_paper_rolls_all();
    dbg!(how_many);
}
