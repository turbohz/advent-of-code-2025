use std::{fmt::Display, path::PathBuf};

use aoc_driver::Part;

#[allow(unused)]
pub trait Solution {

	const DAY: i32;
	const PART: Part;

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

		let day = Self::DAY.to_string();

		let input_file = PathBuf::from("data/inputs/").join(&day).with_extension("txt");
		let cache_file = PathBuf::from("data/cache/").join(&day).with_extension("json");

		aoc_driver::calculate_and_post(
			&cookie, YEAR, Self::DAY, Self::PART,
			Some(input_file),
			Some(cache_file),
			solve
		).map_err(|e| {
			let msg = format!("Solution for day {} rejected: {e:?}",Self::DAY);
			AppError::IncorrectSolution(msg)
		})
	}
}

macro_rules! submit {
	(
		$(#[$struct_meta:meta])*
		$struct_vis:vis
		struct $StructName:ident
		$($rest:tt)?
	) => {
		$(#[$struct_meta])*
		$struct_vis
		struct $StructName
		$($rest)*
		::paste::paste! {
			#[test]
			#[cfg(all(test,feature="solve"))]
			fn [<test_ $StructName:lower _submit>]()-> Result<(), $crate::AppError> {
				<$StructName as $crate::days::Solution>::try_submit()
			}
		}
	};
}

#[allow(unused_imports)]
pub(crate) use submit;

use crate::{AppError, YEAR, cookie};
