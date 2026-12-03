use std::fmt;
use std::io;

use nom::branch::alt;
use nom::character::complete::char;
use nom::character::complete::line_ending;
use nom::combinator::value;
use nom::multi::many1;
use nom::multi::separated_list1;
use nom::IResult;

use lowdim::p2d;
use lowdim::Array2d;
use lowdim::BBox2d;

type Error = Box<dyn std::error::Error>;
type Result<T> = std::result::Result<T, Error>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Square {
    Ground,
    Tree,
}
impl Square {
    fn to_char(self) -> char {
        match self {
            Square::Ground => '.',
            Square::Tree => '#',
        }
    }
}

impl fmt::Display for Square {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}", self.to_char())
    }
}

fn square(i: &str) -> IResult<&str, Square> {
    alt((
        value(Square::Ground, char('.')),
        value(Square::Tree, char('#')),
    ))(i)
}

#[derive(Clone, Debug)]
struct Input {
    map: Array2d<i64, Square>,
}
impl Input {
    fn bbox(&self) -> BBox2d {
        self.map.bbox()
    }
}

impl fmt::Display for Input {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        for y in self.bbox().y_range() {
            for x in self.bbox().x_range() {
                let p = p2d(x, y);
                write!(f, "{}", self.map[p])?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

fn input(i: &str) -> IResult<&str, Input> {
    let (i, lines) = separated_list1(line_ending, many1(square))(i)?;
    let map = Array2d::from_vec(lines);
    Ok((i, Input { map }))
}

fn main() -> Result<()> {
    let input_data = io::read_to_string(io::stdin())?;

    // parse input
    let result = input(&input_data).map_err(|e| e.to_owned())?;

    let input = result.1;
    // println!("{}", input);

    let bbox = input.bbox();

    let mut count = 0;
    for y0 in bbox.y_range() {
        for x0 in bbox.x_start()..(bbox.x_end() - 1) {
            for x1 in (x0 + 1)..bbox.x_end() {
                let p0 = p2d(x0, y0);
                let p1 = p2d(x1, y0);
                let vx = p1 - p0;
                let vy = vx.rotate_right();
                let p2 = p0 + vy;
                let p3 = p1 + vy;
                if [p0, p1, p2, p3]
                    .iter()
                    .all(|&p| input.map.get(p) == Some(&Square::Tree))
                {
                    count += 1;
                }
            }
        }
    }
    let result1 = count;

    let mut count = 0;
    for y0 in bbox.y_start()..(bbox.y_end() - 1) {
        for x0 in bbox.x_start()..(bbox.x_end() - 1) {
            let p0 = p2d(x0, y0);
            if input.map[p0] == Square::Tree {
                for y1 in y0..bbox.y_end() {
                    for x1 in (x0 + 1)..bbox.x_end() {
                        let p1 = p2d(x1, y1);
                        if input.map[p1] == Square::Tree {
                            let v1 = p1 - p0;
                            let v2 = v1.rotate_left();
                            let p2 = p0 + v2;
                            let p3 = p1 + v2;
                            if input.map.get(p2) == Some(&Square::Tree)
                                && input.map.get(p3) == Some(&Square::Tree)
                            {
                                count += 1;
                            }
                        }
                    }
                }
            }
        }
    }
    let result2 = count;

    println!("Part 1: {}", result1);
    println!("Part 2: {}", result2);

    Ok(())
}
