use std::sync::{Condvar, Mutex};

/// A synchronization primitive that coordinates multiple threads
/// across multiple execution rounds.
///
/// `DynamicBarrier` allows a group of threads to wait until all expected
/// threads have reached a synchronization point before continuing.
///
/// # Fields
///
/// - `state.0`: Number of threads that have reached the current round.
/// - `state.1`: Expected number of threads in the current round.
/// - `state.2`: Current round identifier.
///
/// `Condvar` is used to notify waiting threads when a round is completed.
pub struct DynamicBarrier {
    state: Mutex<(usize, usize, usize)>,
    condvar: Condvar,
}

impl DynamicBarrier {
    /// Creates a new synchronization instance.
    ///
    /// # Arguments
    ///
    /// * `count` - Initial number of threads expected in each round.
    ///
    /// # Returns
    ///
    /// A new `DynamicBarrier` instance.
    pub fn new(count: usize) -> Self {
        Self {
            state: Mutex::new((0, count, 0)),
            condvar: Condvar::new(),
        }
    }

    /// Blocks the calling thread until all expected threads
    /// have reached the synchronization point.
    ///
    /// Once the last thread arrives:
    /// - The arrival counter is reset.
    /// - The round identifier is incremented.
    /// - All waiting threads are notified.
    ///
    /// # Panics
    ///
    /// Panics if the internal mutex is poisoned.
    pub fn wait(&self) {
        let mut state = self.state.lock().unwrap();
        let current_round = state.2;

        state.0 += 1;

        if state.0 == state.1 {
            state.0 = 0;
            state.2 += 1;
            self.condvar.notify_all();
        } else {
            while state.2 == current_round {
                state = self.condvar.wait(state).unwrap();
            }
        }
    }

    /// Updates the expected number of threads.
    ///
    /// # Arguments
    ///
    /// * `count` - New number of threads expected in synchronization.
    ///
    /// If the number of threads already arrived is greater than
    /// or equal to the new expected count, the current round
    /// is completed and waiting threads are notified.
    ///
    /// # Panics
    ///
    /// Panics if the internal mutex is poisoned.
    pub fn update_count(&self, count: usize) {
        let mut state = self.state.lock().unwrap();

        state.1 = count;

        if state.0 >= state.1 {
            state.0 = 0;
            state.2 += 1;
            self.condvar.notify_all();
        }
    }

    /// Returns the current expected number of threads.
    ///
    /// # Returns
    ///
    /// The number of threads expected in the current round.
    ///
    /// # Panics
    ///
    /// Panics if the internal mutex is poisoned.
    pub fn get_count(&self) -> usize {
        let state = self.state.lock().unwrap();
        state.1
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::thread;

    #[test]
    fn test_new() {
        let sync = DynamicBarrier::new(4);

        assert_eq!(sync.get_count(), 4);
    }

    #[test]
    fn test_single_thread_wait() {
        let sync = DynamicBarrier::new(1);
        // A single thread should complete the round immediately.
        sync.wait();
        assert_eq!(sync.get_count(), 1);
    }

    #[test]
    fn test_two_threads_synchronization() {
        let sync = Arc::new(DynamicBarrier::new(2));
        let sync1 = Arc::clone(&sync);
        let sync2 = Arc::clone(&sync);
        let handle1 = thread::spawn(move || {
            sync1.wait();
        });
        let handle2 = thread::spawn(move || {
            sync2.wait();
        });
        handle1.join().unwrap();
        handle2.join().unwrap();
        assert_eq!(sync.get_count(), 2);
    }

    #[test]
    fn test_multiple_rounds() {
        let sync = Arc::new(DynamicBarrier::new(3));

        let mut handles = vec![];

        for _ in 0..3 {
            let sync = Arc::clone(&sync);

            let handle = thread::spawn(move || {
                for _ in 0..5 {
                    sync.wait();
                }
            });

            handles.push(handle);
        }

        for handle in handles {
            handle.join().unwrap();
        }

        assert_eq!(sync.get_count(), 3);
    }

    #[test]
    fn test_update_count() {
        let sync = DynamicBarrier::new(4);

        sync.update_count(2);

        assert_eq!(sync.get_count(), 2);
    }

    #[test]
    fn test_update_count_to_one() {
        let sync = DynamicBarrier::new(4);

        sync.update_count(1);

        assert_eq!(sync.get_count(), 1);
    }
}
