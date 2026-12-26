//! Whether the authority an effect was started under still stands.
//!
//! A decision is made once, before an effect begins. The effect can go on for
//! an hour. Whoever carries it out asks [`Standing::holds`] before it starts and
//! while it runs, and ends it when the answer is no.

use std::fmt;
use std::sync::Arc;

/// Cheap to clone and to ask. The default always holds: it is for effects that
/// no policy file stands behind.
#[derive(Clone, Default)]
pub struct Standing(Option<Arc<dyn Fn() -> bool + Send + Sync>>);

impl Standing {
    pub fn while_true(asks: impl Fn() -> bool + Send + Sync + 'static) -> Self {
        Self(Some(Arc::new(asks)))
    }
    pub fn holds(&self) -> bool {
        self.0.as_ref().is_none_or(|asks| asks())
    }
}

impl fmt::Debug for Standing {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(if self.0.is_some() {
            "Standing(asked)"
        } else {
            "Standing(always)"
        })
    }
}
