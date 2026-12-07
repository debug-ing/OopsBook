use std::ptr;
use std::sync::atomic::{
    AtomicU32,
    AtomicU64,
    Ordering,
};

use libc::*;

#[repr(C)]
pub struct DynamicBarrier {
    state: AtomicU64,
    futex_seq: AtomicU32,
}

impl DynamicBarrier {
    pub fn new(count: u32) -> Self {
        assert!(count > 0);

        Self {
            state: AtomicU64::new(
                (count as u64) << 32
            ),
            futex_seq: AtomicU32::new(0),
        }
    }

    pub fn wait(&self) {
        loop {
            let state = self.state.load(Ordering::Acquire);

            let count = ((state >> 32) & 0xFFFF) as u32;
            let arrived = state as u32;

            let generation = state >> 48;
            let next_arrived = arrived + 1;

            let next = if next_arrived == count {
                ((generation + 1) << 48)
                    | ((count as u64) << 32)
            } else {
                (generation << 48)
                    | ((count as u64) << 32)
                    | next_arrived as u64
            };

            if self.state.compare_exchange(
                state,
                next,
                Ordering::AcqRel,
                Ordering::Acquire,
            ).is_ok() {
                if next_arrived == count {
                    self.wake_all();
                } else {
                    self.wait_generation(generation);
                }

                return;
            }
        }
    }

    pub fn update_count(&self, new_count: u32) {
        assert!(new_count > 0);

        loop {
            let old = self.state.load(Ordering::Acquire);

            let generation = old >> 48;
            let arrived = old as u32;

            let completed = arrived >= new_count;

            let next = if completed {
                ((generation + 1) << 48)
                    | ((new_count as u64) << 32)
            } else {
                (generation << 48)
                    | ((new_count as u64) << 32)
                    | arrived as u64
            };

            if self.state.compare_exchange(
                old,
                next,
                Ordering::AcqRel,
                Ordering::Acquire,
            ).is_ok() {
                if completed {
                    self.wake_all();
                }

                return;
            }
        }
    }

    pub fn get_count(&self) -> u32 {
        ((self.state.load(Ordering::Acquire) >> 32) & 0xFFFF) as u32
    }

    fn wait_generation(&self, target: u64) {
        loop {
            if self.state.load(Ordering::Acquire) >> 48 != target {
                return;
            }

            let seq = self.futex_seq.load(Ordering::Acquire);

            if self.state.load(Ordering::Acquire) >> 48 != target {
                return;
            }

            unsafe {
                syscall(
                    SYS_futex,
                    &self.futex_seq as *const AtomicU32 as *const u32,
                    FUTEX_WAIT,
                    seq,
                    ptr::null::<timespec>(),
                );
            }
        }
    }

    fn wake_all(&self) {
        self.futex_seq.fetch_add(1, Ordering::Release);

        unsafe {
            syscall(
                SYS_futex,
                &self.futex_seq as *const AtomicU32 as *const u32,
                FUTEX_WAKE,
                i32::MAX,
            );
        }
    }
}

unsafe impl Send for DynamicBarrier {}
unsafe impl Sync for DynamicBarrier {}


#[cfg(test)]
mod tests {
    use super::*;
    use std::ptr;

    struct SharedBarrier {
        ptr: *mut DynamicBarrier,
    }

    impl SharedBarrier {
        fn new(count: u32) -> Self {
            unsafe {
                let ptr = libc::mmap(
                    ptr::null_mut(),
                    std::mem::size_of::<DynamicBarrier>(),
                    libc::PROT_READ | libc::PROT_WRITE,
                    libc::MAP_SHARED | libc::MAP_ANONYMOUS,
                    -1,
                    0,
                );

                assert_ne!(ptr, libc::MAP_FAILED);

                let barrier = ptr as *mut DynamicBarrier;

                barrier.write(DynamicBarrier::new(count));

                Self { ptr: barrier }
            }
        }

        fn get(&self) -> &DynamicBarrier {
            unsafe { &*self.ptr }
        }
    }

    impl Drop for SharedBarrier {
        fn drop(&mut self) {
            unsafe {
                ptr::drop_in_place(self.ptr);

                libc::munmap(
                    self.ptr as *mut libc::c_void,
                    std::mem::size_of::<DynamicBarrier>(),
                );
            }
        }
    }

    fn fork_process<F>(f: F) -> libc::pid_t
    where
        F: FnOnce(),
    {
        unsafe {
            let pid = libc::fork();

            assert!(pid >= 0);

            if pid == 0 {
                f();
                libc::_exit(0);
            }

            pid
        }
    }

    fn wait_process(pid: libc::pid_t) {
        unsafe {
            let mut status = 0;

            assert_eq!(
                libc::waitpid(pid, &mut status, 0),
                pid
            );

            assert!(libc::WIFEXITED(status));
            assert_eq!(libc::WEXITSTATUS(status), 0);
        }
    }

    #[test]
    fn test_new() {
        let barrier = SharedBarrier::new(4);

        assert_eq!(barrier.get().get_count(), 4);
    }

    #[test]
    fn test_four_processes() {
        let barrier = SharedBarrier::new(4);

        let mut children = Vec::new();

        for _ in 0..4 {
            let ptr = barrier.ptr as usize;

            let pid = fork_process(move || {
                let barrier = unsafe {
                    &*(ptr as *const DynamicBarrier)
                };

                barrier.wait();
            });

            children.push(pid);
        }

        for pid in children {
            wait_process(pid);
        }
    }

    #[test]
    fn test_update_count() {
        let barrier = SharedBarrier::new(4);

        assert_eq!(barrier.get().get_count(), 4);

        barrier.get().update_count(2);

        assert_eq!(barrier.get().get_count(), 2);

        barrier.get().update_count(8);

        assert_eq!(barrier.get().get_count(), 8);
    }

    #[test]
    fn test_process_shared_generation() {
        let barrier = SharedBarrier::new(2);

        let ptr = barrier.ptr as usize;

        let child = fork_process(move || {
            let barrier = unsafe {
                &*(ptr as *const DynamicBarrier)
            };

            barrier.wait();
        });

        barrier.get().wait();

        wait_process(child);
    }
}
