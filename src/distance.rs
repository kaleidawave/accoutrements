use crate::matrix::Vec2;
use std::cmp::min;

// TODO sound replacement. and should take delta for performance

/// TODO can this be made faster?
///
/// ```rust
/// use accoutrements::distance::levenshtein_distance;
/// assert_eq!(levenshtein_distance(b"book", b"back"), 2);
/// assert_eq!(levenshtein_distance(b"uninformed", b"uniformed"), 1);
/// ```
#[must_use]
pub fn levenshtein_distance<T>(lhs: &[T], rhs: &[T]) -> u8
where
	T: PartialEq,
{
	let (m, n) = (lhs.len(), rhs.len());
	let mut d: Vec2<u8> = Vec2::new(0u8, [m, n]);
	for i in 0..m {
		d.set([i, 0], i as u8);
	}
	for j in 0..n {
		d.set([0, j], j as u8);
	}
	for i in 1..m {
		for j in 1..n {
			let left: &T = &lhs[i];
			let right: &T = &rhs[j];
			let sub_cost = u8::from(left != right);
			let value = min3(
				d.get([i - 1, j]) + 1,
				d.get([i, j - 1]) + 1,
				d.get([i - 1, j - 1]) + sub_cost,
			);
			d.set([i, j], value);
		}
	}

	*d.get([m - 1, n - 1])
}

/// TODO can this be made faster?
///
/// ```rust
/// use accoutrements::distance::damerau_levenshtein_distance;
/// assert_eq!(damerau_levenshtein_distance(b"book", b"back"), 2);
/// assert_eq!(damerau_levenshtein_distance(b"uninformed", b"uniformed"), 1);
/// ```
pub fn damerau_levenshtein_distance<T>(lhs: &[T], rhs: &[T]) -> u8
where
	T: PartialEq,
{
	let (m, n) = (lhs.len(), rhs.len());
	let mut d: Vec2<u8> = Vec2::new(0u8, [m, n]);
	for i in 0..m {
		d.set([i, 0], i as u8);
	}
	for j in 0..n {
		d.set([0, j], j as u8);
	}
	for i in 1..m {
		for j in 1..n {
			let left: &T = &lhs[i];
			let right: &T = &rhs[j];
			let sub_cost = u8::from(left != right);
			let mut value = min3(
				d.get([i - 1, j]) + 1,
				d.get([i, j - 1]) + 1,
				d.get([i - 1, j - 1]) + sub_cost,
			);
			// Difference to the regular `levenshtein_distance`
			if i > 1 && j > 1 && left == &rhs[j - 1] && &lhs[i - 1] == right {
				value = min(value, d.get([i - 2, j - 2]) + sub_cost);
			}
			d.set([i, j], value);
		}
	}

	*d.get([m - 1, n - 1])
}

pub fn min3(a: u8, b: u8, c: u8) -> u8 {
	min(a, min(b, c))
}
