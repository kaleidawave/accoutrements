// TODO can this be made faster?
#[must_use]
pub fn levenshtein_distance(lhs: &str, rhs: &str) -> u8 {
	let (n, m) = (lhs.len(), rhs.len());
	let mut d = vec![0u8; n * m];
	for i in 0..n {
		d[i] = i as u8;
	}
	for j in 0..m {
		d[j * n] = j as u8;
	}
	for i in 1..m {
		for j in 1..n {
			// TODO `unwrap_or_default`
			let left: u8 = lhs.as_bytes().get(i).copied().unwrap_or_default();
			let right: u8 = rhs.as_bytes().get(j).copied().unwrap_or_default();
			let sub_cost = u8::from(left != right);
			d[i * n + j] = std::cmp::min(
				std::cmp::min(d[(i - 1) * n + j] + 1, d[i * n + (j - 1)] + 1),
				d[(i - 1) * n + (j - 1)] + sub_cost,
			);
		}
	}

	*d.last().unwrap()
}

// TODO damerau_levenshtein + vowel replacement
