//! Utilities for `std::cmp`

/// K is sorted
#[derive(Debug)]
pub struct GroupOrder<K, V>(pub K, pub V);

impl<K, V> PartialEq for GroupOrder<K, V>
where
	K: PartialEq,
{
	fn eq(&self, other: &Self) -> bool {
		self.0.eq(&other.0)
	}
}

impl<K, V> Eq for GroupOrder<K, V> where K: PartialEq {}

impl<K, V> Ord for GroupOrder<K, V>
where
	K: Ord + PartialEq,
{
	fn cmp(&self, other: &Self) -> std::cmp::Ordering {
		self.0.cmp(&other.0)
	}
}

impl<K, V> PartialOrd for GroupOrder<K, V>
where
	K: PartialOrd + Ord,
{
	fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
		Some(self.cmp(other))
	}
}

#[derive(Debug, PartialEq, Eq)]
pub struct OrderFirst<K1, K2>(pub K1, pub K2);

impl<K1, K2> Ord for OrderFirst<K1, K2>
where
	K1: Ord,
	K2: Ord,
{
	fn cmp(&self, other: &Self) -> std::cmp::Ordering {
		let first_result = self.0.cmp(&other.0);
		if let std::cmp::Ordering::Equal = first_result {
			self.1.cmp(&other.1)
		} else {
			first_result
		}
	}
}

impl<K1, K2> PartialOrd for OrderFirst<K1, K2>
where
	K1: Ord,
	K2: Ord,
{
	fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
		Some(self.cmp(other))
	}
}
