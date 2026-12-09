use std::fmt;

pub struct WithPostfix(usize, &'static str);

#[must_use]
pub fn with_postfix(n: usize, postfix: &'static str) -> WithPostfix {
	WithPostfix(n, postfix)
}

impl fmt::Display for WithPostfix {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> Result<(), fmt::Error> {
		let WithPostfix(value, postfix) = self;
		match value {
			0..1_000 => {
				write!(f, "{value}{postfix}")
			}
			1_000..1_000_000 => {
				write!(f, "{value}k{postfix}", value = value / 1_000)
			}
			1_000_000..1_000_000_000 => {
				write!(f, "{value}m{postfix}", value = value / 1_000_000)
			}
			1_000_000_000.. => {
				write!(f, "{value}g{postfix}", value = value / 1_000_000_000)
			}
		}
	}
}
