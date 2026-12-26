//! Whether the authority an effect was started under still stands.
//!
//! A decision is made once, before an effect begins. The effect can go on for
//! an hour. There are two guarantees, and they are not the same:
//!
//! * [`Standing::watch`] *ends* an effect after its authority is withdrawn. It
//!   asks again and again, so there is an interval, [`EVERY`] and the time to
//!   stop, in which the effect goes on. What it does to the world in that
//!   interval has happened. This is for effects that are contained: they work on
//!   a copy, and nothing of it counts until a final step.
//! * [`Standing::finally`] *prevents* a final step, one that cannot be taken
//!   back. It asks and acts while it holds the lock a withdrawal has to take, so
//!   there is no interval: either the step was done before the withdrawal, or it
//!   is not done.

use std::fmt;
use std::fs::{File, OpenOptions};
use std::path::{Path, PathBuf};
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
pub struct Standing {
    asks: Option<Arc<dyn Fn() -> bool + Send + Sync>>,
    /// What a withdrawal locks, when it is one that takes a lock.
    lock: Option<PathBuf>,
}

/// How a final step was kept from being done without authority.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Guard {
    /// The withdrawal and the step exclude each other.
    Atomic,
    /// Asked right before. Whoever changes the policy takes no lock, so what is
    /// changed between the question and the step comes too late.
    AskedBefore,
}

impl Guard {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Atomic => "atomic",
            Self::AskedBefore => "asked_before",
        }
    }
}

/// Opens the lock that withdrawals and final steps share.
pub fn open_lock(path: &Path) -> std::io::Result<File> {
    OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(path)
}

impl Standing {
    /// For effects that no policy file stands behind.
    pub fn always() -> Self {
        Self {
            asks: None,
            lock: None,
        }
    }
    pub fn while_true(asks: impl Fn() -> bool + Send + Sync + 'static) -> Self {
        Self {
            asks: Some(Arc::new(asks)),
            lock: None,
        }
    }
    /// Names the lock that every withdrawal takes before it changes the answer.
    pub fn locked_by(mut self, lock: PathBuf) -> Self {
        self.lock = Some(lock);
        self
    }
    /// Does a step that cannot be taken back, if authority still stands, and
    /// says how that was made sure. Keep the step short: a withdrawal waits for
    /// it. `None` when authority is gone; then nothing was done.
    pub fn finally<T>(&self, step: impl FnOnce() -> T) -> std::io::Result<Option<(T, Guard)>> {
        // Held until the step is done. Without it nothing is known, so nothing is done.
        let _held = match &self.lock {
            Some(path) => {
                let lock = open_lock(path)?;
                lock.lock_shared()?;
                Some(lock)
            }
            None => None,
        };
        // What never changes needs no lock.
        let guard = if self.lock.is_some() || self.asks.is_none() {
            Guard::Atomic
        } else {
            Guard::AskedBefore
        };
        Ok(self.holds().then(|| (step(), guard)))
    }
    /// Asks now, and waits for the answer.
    pub fn holds(&self) -> bool {
        self.asks.as_ref().is_none_or(|asks| asks())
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
        if let Some(asks) = self.asks.clone() {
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
            patience: self.asks.is_some().then_some(patience),
        }
    }
}

impl fmt::Debug for Standing {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(if self.asks.is_some() {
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

    /// Withdrawals and final steps race. No step may be done after a withdrawal
    /// has returned, however the two fall.
    #[test]
    fn no_final_step_is_done_after_a_withdrawal() {
        let dir = std::env::temp_dir().join(crate::ids::random_id("standing").unwrap());
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("lock");
        let mut refused = 0;
        for _ in 0..40 {
            let allowed = Arc::new(AtomicBool::new(true));
            let withdrawn = AtomicBool::new(false);
            let standing = {
                let allowed = Arc::clone(&allowed);
                Standing::while_true(move || {
                    let answer = allowed.load(Ordering::SeqCst);
                    // The answer is old by the time it is used.
                    std::thread::sleep(Duration::from_micros(300));
                    answer
                })
                .locked_by(path.clone())
            };
            std::thread::scope(|scope| {
                scope.spawn(|| {
                    std::thread::sleep(Duration::from_micros(500));
                    let lock = open_lock(&path).unwrap();
                    lock.lock().unwrap();
                    allowed.store(false, Ordering::SeqCst);
                    drop(lock);
                    withdrawn.store(true, Ordering::SeqCst);
                });
                while let Some((late, guard)) = standing
                    .finally(|| withdrawn.load(Ordering::SeqCst))
                    .unwrap()
                {
                    assert!(!late, "a step was done after the withdrawal had returned");
                    assert_eq!(guard, Guard::Atomic);
                }
                refused += 1;
            });
        }
        assert_eq!(refused, 40);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_final_step_says_when_nothing_could_be_locked() {
        let asked = Standing::while_true(|| true);
        assert_eq!(asked.finally(|| 1).unwrap(), Some((1, Guard::AskedBefore)));
        assert_eq!(Standing::while_true(|| false).finally(|| 1).unwrap(), None);
        // A lock that cannot be opened is no permission.
        let nowhere = asked.locked_by("/no/such/folder/lock".into());
        assert!(nowhere.finally(|| 1).is_err());
    }
}
