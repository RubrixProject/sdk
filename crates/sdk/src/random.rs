use core::ops::Range;

/// Random numbers that are the same whenever the same tick is repeated.
///
/// Take it from [`World::random`](crate::World::random). Not suitable for secrets.
#[derive(Clone, Debug)]
pub struct Random(u64);

impl Random {
    pub const fn new(seed: u64) -> Random {
        Random(seed)
    }
    /// Any whole number.
    pub fn number(&mut self) -> u64 {
        // SplitMix64: small, fast, and good for every seed including zero.
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    /// From 0 up to, but not including, 1.
    pub fn unit(&mut self) -> f32 {
        (self.number() >> 40) as f32 * (1.0 / (1u32 << 24) as f32)
    }
    /// From `range.start` up to `range.end`.
    pub fn range(&mut self, range: Range<f32>) -> f32 {
        range.start + self.unit() * (range.end - range.start)
    }
    /// One of 0, 1, ... `count - 1`. Zero if `count` is zero.
    pub fn below(&mut self, count: u32) -> u32 {
        (((self.number() >> 32) * u64::from(count)) >> 32) as u32
    }
    /// True in about `share` of all cases, for example 0.25 for every fourth.
    pub fn chance(&mut self, share: f32) -> bool {
        self.unit() < share
    }
}
