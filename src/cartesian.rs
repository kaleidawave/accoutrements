/// n-ary Cartesian product
pub struct BigCartesianProduct<T> {
	choices: Vec<Vec<T>>,
	remaining: usize,
}

impl<T> BigCartesianProduct<T> {
	#[must_use]
	pub fn new(choices: Vec<Vec<T>>) -> Self {
		let remaining = choices.iter().map(std::vec::Vec::len).product();
		Self { choices, remaining }
	}
}

impl<T> Iterator for BigCartesianProduct<T>
where
	T: Clone,
{
	type Item = Vec<T>;

	fn next(&mut self) -> Option<Self::Item> {
		if self.remaining > 0 {
			let mut cur = self.remaining - 1;
			let mut items: Vec<T> = Vec::with_capacity(self.choices.len());
			for choices in &self.choices {
				// invert the index purely for aesthetics
				let idx = choices.len() - ((cur % choices.len()) + 1);
				let item = choices[idx].clone();
				cur /= choices.len();
				items.push(item);
			}
			self.remaining -= 1;
			Some(items)
		} else {
			None
		}
	}

	fn size_hint(&self) -> (usize, Option<usize>) {
		(self.remaining, Some(self.remaining))
	}
}

pub struct BigCartesianProductMap<K, V> {
	keys: Vec<K>,
	product: BigCartesianProduct<V>,
}

impl<K, V> BigCartesianProductMap<K, V> {
	pub fn new(map: impl IntoIterator<Item = (K, Vec<V>)>) -> Self {
		let (keys, values): (Vec<K>, Vec<Vec<V>>) = map.into_iter().unzip();
		let product = BigCartesianProduct::new(values);
		Self { keys, product }
	}
}

impl<K, V> Iterator for BigCartesianProductMap<K, V>
where
	K: Clone,
	V: Clone,
{
	type Item = Vec<(K, V)>;

	fn next(&mut self) -> Option<Self::Item> {
		let item = self.product.next()?;
		let paired: Vec<_> = self.keys.iter().map(Clone::clone).zip(item).collect();
		Some(paired)
	}

	fn size_hint(&self) -> (usize, Option<usize>) {
		self.product.size_hint()
	}
}
