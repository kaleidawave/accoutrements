/// ```rust
/// use accoutrements::binary::reverse_byte;
///
/// assert_eq!(reverse_byte(0b1000_0000), 0b0000_0001);
/// assert_eq!(reverse_byte(0b1010_0000), 0b0000_0101);
/// assert_eq!(reverse_byte(0b1010_0110), 0b0110_0101);
/// assert_eq!(reverse_byte(0b1010_0111), 0b1110_0101);
/// ```
#[must_use]
pub fn reverse_byte(x: u8) -> u8 {
	// TODO from HD 135
	// u64::rem((x as u64 * 0x2_0202_0202) & 0x108_8442_2010, 1023) as u8
	let mut out = 0;
	for i in 0..u8::BITS {
		if x & (0b1 << i) != 0 {
			out |= 1 << (u8::BITS - i - 1);
		}
	}
	out
}
