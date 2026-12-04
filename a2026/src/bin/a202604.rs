use std::fmt;
use std::fmt::Display;
use std::io;

use nom::branch::alt;
use nom::bytes::complete::tag;
use nom::character::complete::{char, line_ending};
use nom::combinator::{map, value};
use nom::multi::{many1, separated_list1};
use nom::IResult;

type Error = Box<dyn std::error::Error>;
type Result<T> = std::result::Result<T, Error>;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}
impl Color {
    fn to_char(self) -> char {
        match self {
            Color::Red => 'r',
            Color::Orange => 'o',
            Color::Yellow => 'y',
            Color::Green => 'g',
            Color::Blue => 'b',
            Color::Violet => 'v',
        }
    }
}

impl Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.to_char())
    }
}

fn color(i: &str) -> IResult<&str, Color> {
    alt((
        value(Color::Red, char('r')),
        value(Color::Orange, char('o')),
        value(Color::Yellow, char('y')),
        value(Color::Green, char('g')),
        value(Color::Blue, char('b')),
        value(Color::Violet, char('v')),
    ))(i)
}

#[derive(Clone, Debug, PartialEq)]
struct Barcode {
    colors: Vec<Option<Color>>,
}

impl Barcode {
    fn colors(&self) -> &[Option<Color>] {
        &self.colors
    }

    fn len(&self) -> usize {
        self.colors.len()
    }

    fn instruction_len(&self) -> usize {
        for i in 1..self.len() {
            if self.can_use_instruction_len(i) {
                return i;
            }
        }
        self.len()
    }

    fn can_use_instruction_len(&self, len: usize) -> bool {
        let mut instructions = vec![None; len];
        for (i, &optional_color) in self.colors.iter().enumerate() {
            match (optional_color, instructions[i % len]) {
                (Some(c0), Some(c1)) if c0 != c1 => return false,
                (Some(c), None) => instructions[i % len] = Some(c),
                _ => (),
            }
        }
        true
    }
}

impl From<Vec<Option<Color>>> for Barcode {
    fn from(colors: Vec<Option<Color>>) -> Self {
        Barcode { colors }
    }
}

impl Display for Barcode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for color in &self.colors {
            if let Some(c) = color {
                write!(f, "{}", c)?;
            } else {
                write!(f, "?")?;
            }
        }
        Ok(())
    }
}

fn barcode_color(i: &str) -> IResult<&str, Option<Color>> {
    alt((map(color, |c| Some(c)), value(None, tag("?"))))(i)
}

fn barcode(i: &str) -> IResult<&str, Barcode> {
    let (i, colors) = many1(barcode_color)(i)?;
    Ok((i, Barcode { colors }))
}

fn input(i: &str) -> IResult<&str, Vec<Barcode>> {
    separated_list1(line_ending, barcode)(i)
}

fn main() -> Result<()> {
    let input_data = io::read_to_string(io::stdin())?;

    // parse input
    let result = input(&input_data).map_err(|e| e.to_owned())?;

    let input = result.1;
    // for barcode in &input {
    //     println!("{}", barcode);
    // }

    let result1 = input.iter().map(|b| b.instruction_len()).sum::<usize>();

    let mut colors = vec![];
    for barcode in &input {
        colors.extend(barcode.colors());
    }
    let barcode2 = Barcode::from(colors);
    let result2 = barcode2.instruction_len();

    println!("Part 1: {}", result1);
    println!("Part 2: {}", result2);

    Ok(())
}
