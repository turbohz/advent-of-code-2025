use std::fmt::Display;

use aoc_driver::Part;

#[allow(unused)]
pub trait Solution {

	const DAY: i32;
	const PART: Part;

	// NOTICE: Using impl Diplay causes lifetime issues when calling
	// `aoc_driver::calculate_and_post`
	fn solve(input:&str) -> anyhow::Result<impl Display>;

	fn try_submit() -> Result<(),AppError> {

		let cookie: String = cookie()?;

		let solve = |input: &str| -> String {
			match Self::solve(input) {
				Ok(solution) => solution.to_string(),
				Err(err) => {
					eprintln!("{err}");
					"".to_string()
				}
			}
		};

		aoc_driver::calculate_and_post(
			&cookie, YEAR, Self::DAY, Self::PART,
			Some(format!("inputs/{}.txt",Self::DAY)),
			Some(format!("cache/{}.json",Self::DAY)),
			// NOTICE: Using Solution::solve directly causes lifetimes issue
			solve
		).map_err(|e| {
			let msg = format!("Solution for day {} rejected: {e:?}",Self::DAY);
			AppError::IncorrectSolution(msg)
		})
	}
}

#[allow(unused_macros)]
macro_rules! submit {
	($($part:ty),+) => {
		#[cfg(all(test,feature="solve"))]
		mod submit {
			use super::*;
			$(
				::paste::paste! {
				#[test]
					fn [<test_ $part:lower _submit>]()-> Result<(), $crate::AppError> {
						<$part as $crate::days::Solution>::try_submit()
					}
				}
			)+
		}
	}
}

#[allow(unused_imports)]
pub(crate) use submit;

use crate::{AppError, YEAR, cookie};
