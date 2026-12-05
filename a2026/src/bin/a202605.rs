use std::collections::HashSet;
use std::fmt;
use std::fmt::Display;
use std::io;
use std::str::FromStr;

use nom::branch::alt;
use nom::bytes::complete::tag;
use nom::character::complete::digit1;
use nom::character::complete::one_of;
use nom::combinator::map_res;
use nom::combinator::recognize;
use nom::combinator::value;
use nom::multi::separated_list1;
use nom::IResult;

type Error = Box<dyn std::error::Error>;
type Result<T> = std::result::Result<T, Error>;

fn uint(i: &str) -> IResult<&str, i64> {
    map_res(recognize(digit1), FromStr::from_str)(i)
}

fn digit(i: &str) -> IResult<&str, u32> {
    map_res(recognize(one_of("0123456789")), FromStr::from_str)(i)
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Button {
    Digit(i64),
    Mul(i64),
    Div(i64),
    Replace(u32, u32),
    Oct,
    Bksp,
}
impl Button {
    fn apply(&self, value: i64) -> i64 {
        fn replace_digits(value: i64, a: u32, b: u32) -> i64 {
            let a = char::from_digit(a, 10).unwrap();
            let b = char::from_digit(b, 10).unwrap();

            let digits = format!("{value}");
            let new_digits = digits
                .chars()
                .map(|c| if c == a { b } else { c })
                .collect::<String>();
            i64::from_str(&new_digits).unwrap()
        }
        fn octal(value: i64) -> i64 {
            let octal = format!("{value:o}");
            i64::from_str(&octal).unwrap()
        }
        match self {
            Button::Digit(a) => value * 10 + a,
            Button::Mul(a) => value * a,
            Button::Div(a) => value / a,
            Button::Replace(a, b) => replace_digits(value, *a, *b),
            Button::Oct => octal(value),
            Button::Bksp => value / 10,
        }
    }
}

impl Display for Button {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Button::Digit(a) => write!(f, "[{a}]"),
            Button::Mul(a) => write!(f, "[*{a}]"),
            Button::Div(a) => write!(f, "[/{a}]"),
            Button::Replace(a, b) => write!(f, "[{a}->{b}]"),
            Button::Oct => write!(f, "[oct]"),
            Button::Bksp => write!(f, "[bksp]"),
        }
    }
}

fn button_digit(i: &str) -> IResult<&str, Button> {
    let (i, _) = tag("[")(i)?;
    let (i, a) = uint(i)?;
    let (i, _) = tag("]")(i)?;
    Ok((i, Button::Digit(a)))
}

fn button_mul(i: &str) -> IResult<&str, Button> {
    let (i, _) = tag("[*")(i)?;
    let (i, a) = uint(i)?;
    let (i, _) = tag("]")(i)?;
    Ok((i, Button::Mul(a)))
}

fn button_div(i: &str) -> IResult<&str, Button> {
    let (i, _) = tag("[/")(i)?;
    let (i, a) = uint(i)?;
    let (i, _) = tag("]")(i)?;
    Ok((i, Button::Div(a)))
}

fn button_replace(i: &str) -> IResult<&str, Button> {
    let (i, _) = tag("[")(i)?;
    let (i, a) = digit(i)?;
    let (i, _) = tag("->")(i)?;
    let (i, b) = digit(i)?;
    let (i, _) = tag("]")(i)?;
    Ok((i, Button::Replace(a, b)))
}

fn button_oct(i: &str) -> IResult<&str, Button> {
    value(Button::Oct, tag("[oct]"))(i)
}

fn button_bksp(i: &str) -> IResult<&str, Button> {
    value(Button::Bksp, tag("[bksp]"))(i)
}

fn button(i: &str) -> IResult<&str, Button> {
    alt((
        button_digit,
        button_mul,
        button_div,
        button_replace,
        button_oct,
        button_bksp,
    ))(i)
}

fn input(i: &str) -> IResult<&str, Vec<Button>> {
    separated_list1(tag(" "), button)(i)
}

fn main() -> Result<()> {
    let input_data = io::read_to_string(io::stdin())?;

    // parse input
    let result = input(&input_data).map_err(|e| e.to_owned())?;

    let input = result.1;
    // let mut sep = "";
    // for button in &input {
    //     print!("{}{}", sep, button);
    //     sep = " ";
    // }
    // println!();

    let mut reachable = HashSet::new();
    for b0 in &input {
        for b1 in &input {
            for b2 in &input {
                let n = b2.apply(b1.apply(b0.apply(0)));
                reachable.insert(n);
            }
        }
    }
    let result1 = reachable.iter().sum::<i64>();

    let mut reachable = HashSet::new();
    let mut stack = vec![];

    let n0 = 0;
    reachable.insert(n0);
    stack.push(n0);

    while let Some(n) = stack.pop() {
        for button in &input {
            let n1 = button.apply(n);
            if n1 <= 9999 && !reachable.contains(&n1) {
                reachable.insert(n1);
                stack.push(n1);
            }
        }
    }
    let result2 = reachable.iter().sum::<i64>();

    println!("Part 1: {}", result1);
    println!("Part 2: {}", result2);

    Ok(())
}
