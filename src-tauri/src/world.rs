//! Headless, deterministic world clock. Rendering and window lifetime have no role here.
use serde::{Deserialize, Serialize};

pub trait Rules {
    const ID: &'static str;
    fn identity(&self) -> &'static str {
        Self::ID
    }
    const VERSION: u32;
    fn advance(&mut self, tick: u64);
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct World<R> {
    pub ruleset_id: String,
    pub ruleset_version: u32,
    pub tick: u64,
    pub state: R,
}
impl<R: Rules + Default> Default for World<R> {
    fn default() -> Self {
        Self {
            ruleset_id: R::ID.into(),
            ruleset_version: R::VERSION,
            tick: 0,
            state: R::default(),
        }
    }
}
impl<R: Rules> World<R> {
    pub fn advance(&mut self) {
        self.tick += 1;
        self.state.advance(self.tick);
    }
    pub fn compatible(&self) -> bool {
        self.ruleset_id == self.state.identity() && self.ruleset_version == R::VERSION
    }
}
