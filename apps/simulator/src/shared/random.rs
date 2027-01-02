use rand::{RngExt, SeedableRng, rngs::StdRng};
use std::{
    f64::consts::TAU,
    hash::{DefaultHasher, Hash, Hasher},
};
use uuid::Uuid;

pub struct Dice(StdRng);

impl Dice {
    pub fn new(seed: u64, purpose: impl Hash) -> Self {
        let mut hasher = DefaultHasher::new();
        seed.hash(&mut hasher);
        purpose.hash(&mut hasher);
        Self(StdRng::seed_from_u64(hasher.finish()))
    }

    pub fn share(&mut self) -> f64 {
        self.0.random()
    }

    pub fn between(&mut self, range: [f64; 2]) -> f64 {
        range[0] + (range[1] - range[0]) * self.share()
    }

    pub fn is_lucky(&mut self, percent: f64) -> bool {
        self.share() * 100.0 < percent
    }

    pub fn index(&mut self, length: usize) -> usize {
        self.0.random_range(0..length.max(1))
    }

    pub fn pick<'a, T>(&mut self, items: &'a [T]) -> Option<&'a T> {
        items.get(self.index(items.len()))
    }

    pub fn normal(&mut self) -> f64 {
        let radius = (-2.0 * (1.0 - self.share()).ln()).sqrt();
        radius * (TAU * self.share()).cos()
    }

    pub fn uuid(&mut self) -> Uuid {
        uuid::Builder::from_random_bytes(self.0.random()).into_uuid()
    }
}
