use core::str::FromStr;

use std::collections::HashMap;
use std::io;

use nom::character::complete::digit1;
use nom::character::complete::line_ending;
use nom::combinator::map_res;
use nom::combinator::recognize;
use nom::multi::separated_list1;
use nom::IResult;

type Error = Box<dyn std::error::Error>;
type Result<T> = std::result::Result<T, Error>;

fn uint(i: &str) -> IResult<&str, i64> {
    map_res(recognize(digit1), FromStr::from_str)(i)
}

fn input(i: &str) -> IResult<&str, Vec<i64>> {
    separated_list1(line_ending, uint)(i)
}

fn main() -> Result<()> {
    let input_data = io::read_to_string(io::stdin())?;

    // parse input
    let result = input(&input_data).map_err(|e| e.to_owned())?;

    let input = result.1;
    // for id in &input {
    //     println!("{}", id);
    // }

    let mut counts = HashMap::new();
    for id in &input {
        let entry = counts.entry(id).or_insert(0);
        *entry += 1;
    }

    // Put the counts first for sorting in ascending order of counts.
    let mut count_id_pairs = counts
        .iter()
        .map(|(&id, count)| (count, id))
        .collect::<Vec<_>>();
    count_id_pairs.sort();

    let len = count_id_pairs.len();
    let result1 = count_id_pairs[(len - 3)..]
        .iter()
        .map(|&(_, id)| id)
        .product::<i64>();

    let result2 = count_id_pairs[..3]
        .iter()
        .map(|&(_, id)| id)
        .product::<i64>();

    println!("Part 1: {}", result1);
    println!("Part 2: {}", result2);

    Ok(())
}
