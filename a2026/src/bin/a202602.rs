use std::collections::HashMap;
use std::fmt;
use std::fmt::Display;
use std::io;

use nom::branch::alt;
use nom::character::complete::char;
use nom::combinator::value;
use nom::multi::many1;
use nom::IResult;

type Error = Box<dyn std::error::Error>;
type Result<T> = std::result::Result<T, Error>;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}
impl Waypoint {
    const VALUES: &[Waypoint] = &[
        Waypoint::Red,
        Waypoint::Orange,
        Waypoint::Yellow,
        Waypoint::Green,
        Waypoint::Blue,
        Waypoint::Violet,
    ];

    pub fn at(distance: usize) -> Waypoint {
        Self::VALUES[distance % 6]
    }

    fn to_char(self) -> char {
        match self {
            Waypoint::Red => 'r',
            Waypoint::Orange => 'o',
            Waypoint::Yellow => 'y',
            Waypoint::Green => 'g',
            Waypoint::Blue => 'b',
            Waypoint::Violet => 'v',
        }
    }
}

impl Display for Waypoint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.to_char())
    }
}

fn waypoint(i: &str) -> IResult<&str, Waypoint> {
    alt((
        value(Waypoint::Red, char('r')),
        value(Waypoint::Orange, char('o')),
        value(Waypoint::Yellow, char('y')),
        value(Waypoint::Green, char('g')),
        value(Waypoint::Blue, char('b')),
        value(Waypoint::Violet, char('v')),
    ))(i)
}

fn input(i: &str) -> IResult<&str, Vec<Waypoint>> {
    many1(waypoint)(i)
}

fn main() -> Result<()> {
    let input_data = io::read_to_string(io::stdin())?;

    // parse input
    let result = input(&input_data).map_err(|e| e.to_owned())?;

    let input = result.1;
    // for waypoint in &input {
    //     print!("{}", waypoint);
    // }
    // println!();

    let mut distance = 0;
    for &waypoint in &input {
        loop {
            distance += 1;
            if waypoint == Waypoint::at(distance) {
                break;
            }
        }
    }
    let result1 = distance;

    let mut counts = HashMap::new();
    for waypoint in &input {
        let entry = counts.entry(waypoint).or_insert(0);
        *entry += 1;
    }

    let order = &[
        Waypoint::Red,
        Waypoint::Violet,
        Waypoint::Blue,
        Waypoint::Green,
        Waypoint::Yellow,
        Waypoint::Orange,
    ];
    let mut distance = 0;
    for &waypoint in order {
        let &count = counts.get(&waypoint).unwrap_or(&0);

        // This could be done more efficiently, but KISS.
        for _ in 0..count {
            loop {
                distance += 1;
                if waypoint == Waypoint::at(distance) {
                    break;
                }
            }
        }
    }
    let result2 = distance;

    println!("Part 1: {}", result1);
    println!("Part 2: {}", result2);

    Ok(())
}
