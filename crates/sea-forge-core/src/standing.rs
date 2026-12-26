//! Whether the authority an effect was started under still stands.
//!
//! A decision is made once, before an effect begins. The effect can go on for
//! an hour. Whoever carries it out asks [`Standing::holds`] before it starts,
//! keeps a [`Watch`] while it runs, and ends it when the answer is no.

use std::fmt;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// How often a watch asks. A withdrawal reaches a running effect within this
/// time and the time its executor takes to look.
const EVERY: Duration = Duration::from_millis(500);
/// A question that has had no answer for this long is answered with no.
const PATIENCE: Duration = Duration::from_secs(30);

/// The question itself. There is no default on purpose: whoever starts an
/// effect says where its authority stands.
#[derive(Clone)]
pub struct Standing(Option<Arc<dyn Fn() -> bool + Send + Sync>>);

impl Standing {
    /// For effects that no policy file stands behind.
    pub fn always() -> Self {
        Self(None)
    }
    pub fn while_true(asks: impl Fn() -> bool + Send + Sync + 'static) -> Self {
        Self(Some(Arc::new(asks)))
    }
    /// Asks now, and waits for the answer.
    pub fn holds(&self) -> bool {
        self.0.as_ref().is_none_or(|asks| asks())
    }
    /// Asks again and again on a thread of its own, so that a slow answer never
    /// holds up whoever carries the effect out.
    pub fn watch(&self) -> Watch {
        self.watch_with(EVERY, PATIENCE)
    }
    fn watch_with(&self, every: Duration, patience: Duration) -> Watch {
        let shared = Arc::new(Shared {
            lost: AtomicBool::new(false),
            done: AtomicBool::new(false),
            answered: Mutex::new(Instant::now()),
        });
        if let Some(asks) = self.0.clone() {
            let shared = Arc::clone(&shared);
            std::thread::spawn(move || {
                while !shared.done.load(Ordering::Acquire) {
                    if !asks() {
                        shared.lost.store(true, Ordering::Release);
                        return;
                    }
                    if let Ok(mut answered) = shared.answered.lock() {
                        *answered = Instant::now();
                    }
                    std::thread::sleep(every);
                }
            });
        }
        Watch {
            shared,
            patience: self.0.is_some().then_some(patience),
        }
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

struct Shared {
    lost: AtomicBool,
    done: AtomicBool,
    answered: Mutex<Instant>,
}

/// The latest answer. Once it is no it stays no. Dropping it ends the asking.
pub struct Watch {
    shared: Arc<Shared>,
    patience: Option<Duration>,
}

impl Watch {
    /// Never waits.
    pub fn holds(&self) -> bool {
        let silent = self.patience.is_some_and(|patience| {
            self.shared
                .answered
                .lock()
                .map_or(true, |answered| answered.elapsed() > patience)
        });
        if silent {
            self.shared.lost.store(true, Ordering::Release);
        }
        !self.shared.lost.load(Ordering::Acquire)
    }
}

impl Drop for Watch {
    fn drop(&mut self) {
        self.shared.done.store(true, Ordering::Release);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SOON: Duration = Duration::from_millis(5);

    fn ends(watch: &Watch) -> bool {
        (0..400).any(|_| {
            std::thread::sleep(SOON);
            !watch.holds()
        })
    }

    #[test]
    fn a_lost_answer_stays_lost() {
        let asked = Arc::new(Mutex::new(0));
        let count = Arc::clone(&asked);
        // Yes, no, and yes ever after.
        let watch = Standing::while_true(move || {
            let mut count = count.lock().unwrap();
            *count += 1;
            *count != 2
        })
        .watch_with(SOON, PATIENCE);
        assert!(ends(&watch));
        std::thread::sleep(SOON * 10);
        assert!(!watch.holds());
        assert_eq!(*asked.lock().unwrap(), 2);
    }

    #[test]
    fn a_question_without_an_answer_neither_waits_nor_holds() {
        let watch = Standing::while_true(|| {
            std::thread::sleep(Duration::from_secs(3));
            true
        })
        .watch_with(SOON, Duration::from_millis(200));
        let started = Instant::now();
        assert!(watch.holds());
        assert!(started.elapsed() < Duration::from_millis(150));
        assert!(ends(&watch));
    }

    #[test]
    fn what_no_file_stands_behind_always_holds() {
        let watch = Standing::always().watch_with(SOON, Duration::ZERO);
        std::thread::sleep(SOON);
        assert!(watch.holds());
    }
}
