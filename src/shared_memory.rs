use libc::*;
use std::mem::size_of;
use std::ptr;
use rand::prelude::SliceRandom;

pub const MAX_PROCESSES: usize = 4;
pub const MAX_POINTS: usize = 49;
pub const ID_LEN: usize = 32;
pub const COLOR_LEN: usize = 16;


#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedProcess {
    pub id: [u8; ID_LEN],
    pub color: [u8; COLOR_LEN],
    pub point: i32,
    pub next_point: i32,
    pub count_me: usize,
    pub count: usize,
    pub broken_count: usize,
    pub moves_count: i32,
    // pub visited_points: HashMap<i32, bool>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedPoint {
    pub status: bool,
    pub owner: i32,
    pub notes: [usize; MAX_PROCESSES],
}

#[repr(C)]
pub struct SharedMemory {
    pub mutex: pthread_mutex_t,
    pub barrier: pthread_barrier_t,

    pub processes: [SharedProcess; MAX_PROCESSES],
    pub points: [SharedPoint; MAX_POINTS],
}

pub fn create_shared_memory(broken_points_count: usize) -> *mut SharedMemory {
    unsafe {
        let ptr = mmap(
            ptr::null_mut(),
            size_of::<SharedMemory>(),
            PROT_READ | PROT_WRITE,
            MAP_SHARED | MAP_ANONYMOUS,
            -1,
            0,
        ) as *mut SharedMemory;

        if ptr == MAP_FAILED as *mut SharedMemory {
            panic!("mmap failed");
        }

        // Initialize shared memory
        ptr::write_bytes(ptr, 0, 1);

        // Initialize mutex
        let mut mutex_attr: pthread_mutexattr_t = std::mem::zeroed();

        pthread_mutexattr_init(&mut mutex_attr);
        pthread_mutexattr_setpshared(
            &mut mutex_attr,
            PTHREAD_PROCESS_SHARED,
        );

        pthread_mutex_init(
            &mut (*ptr).mutex,
            &mutex_attr,
        );

        pthread_mutexattr_destroy(&mut mutex_attr);

        // Initialize barrier
        let mut barrier_attr: pthread_barrierattr_t =
            std::mem::zeroed();

        pthread_barrierattr_init(&mut barrier_attr);

        pthread_barrierattr_setpshared(
            &mut barrier_attr,
            PTHREAD_PROCESS_SHARED,
        );

        pthread_barrier_init(
            &mut (*ptr).barrier,
            &barrier_attr,
            MAX_PROCESSES as u32,
        );

        pthread_barrierattr_destroy(&mut barrier_attr);

        // Initialize point data
        for i in 0..MAX_POINTS {
            (*ptr).points[i] = SharedPoint {
                status: true,
                owner: -1,
                notes: [0; MAX_PROCESSES],
            };
        }
        let mut indices: Vec<usize> = (0..MAX_POINTS).collect();
        indices.shuffle(&mut rand::rng());
        // Mark broken_points_count points as broken
        for &i in indices.iter().take(broken_points_count) {
            (*ptr).points[i].status = false;
        }
        ptr
    }
}

impl SharedMemory {
    pub fn register_process(
        &mut self,
        process_id: usize,
        id: &str,
        color: &str,
        point: i32,
        next_point: i32,
        count_me: usize,
        count: usize,
        broken_count: usize,
        moves_count: i32,
    ) {
        if process_id >= MAX_PROCESSES {
            return;
        }

        let mut id_bytes = [0u8; ID_LEN];
        let mut color_bytes = [0u8; COLOR_LEN];

        let id_len = id.len().min(ID_LEN);
        let color_len = color.len().min(COLOR_LEN);

        id_bytes[..id_len]
            .copy_from_slice(&id.as_bytes()[..id_len]);

        color_bytes[..color_len]
            .copy_from_slice(&color.as_bytes()[..color_len]);

        unsafe {
            pthread_mutex_lock(&mut self.mutex);

            self.processes[process_id] = SharedProcess {
                id: id_bytes,
                color: color_bytes,
                point,
                next_point,
                count_me,
                count,
                broken_count,
                moves_count,
            };

            self.points[point as usize].owner = process_id as i32;
            
            pthread_mutex_unlock(&mut self.mutex);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    unsafe fn cleanup_shared_memory(shared: *mut SharedMemory) {
        if shared.is_null() {
            return;
        }

        pthread_mutex_destroy(&mut (*shared).mutex);
        pthread_barrier_destroy(&mut (*shared).barrier);

        munmap(
            shared as *mut _,
            size_of::<SharedMemory>(),
        );
    }

    #[test]
    fn test_create_shared_memory() {
        unsafe {
            let shared = create_shared_memory(10);

            assert!(!shared.is_null());

            cleanup_shared_memory(shared);
        }
    }

    #[test]
    fn test_initial_points_status() {
        unsafe {
            let shared = create_shared_memory(0);

            for i in 0..MAX_POINTS {
                assert!(
                    (*shared).points[i].status,
                    "Point {} should be available",
                    i
                );
            }

            cleanup_shared_memory(shared);
        }
    }

    #[test]
    fn test_initial_points_owner() {
        unsafe {
            let shared = create_shared_memory(5);

            for i in 0..MAX_POINTS {
                assert_eq!(
                    (*shared).points[i].owner,
                    -1,
                    "Point {} should have owner -1",
                    i
                );
            }

            cleanup_shared_memory(shared);
        }
    }

    #[test]
    fn test_initial_points_notes() {
        unsafe {
            let shared = create_shared_memory(5);

            for i in 0..MAX_POINTS {
                assert_eq!(
                    (*shared).points[i].notes,
                    [0; MAX_PROCESSES],
                    "Point {} notes should be initialized to zero",
                    i
                );
            }

            cleanup_shared_memory(shared);
        }
    }

    #[test]
    fn test_broken_points_count() {
        unsafe {
            let broken_count = 15;

            let shared = create_shared_memory(broken_count);

            let actual_broken_count = (*shared)
                .points
                .iter()
                .filter(|point| !point.status)
                .count();

            assert_eq!(
                actual_broken_count,
                broken_count,
                "Incorrect number of broken points"
            );

            cleanup_shared_memory(shared);
        }
    }

    #[test]
    fn test_broken_points_are_unique() {
        unsafe {
            let broken_count = 20;

            let shared = create_shared_memory(broken_count);

            let broken_points: HashSet<usize> = (*shared)
                .points
                .iter()
                .enumerate()
                .filter(|(_, point)| !point.status)
                .map(|(index, _)| index)
                .collect();

            assert_eq!(
                broken_points.len(),
                broken_count,
                "Broken points should be unique"
            );

            cleanup_shared_memory(shared);
        }
    }

    #[test]
    fn test_all_points_broken() {
        unsafe {
            let shared = create_shared_memory(MAX_POINTS);

            for i in 0..MAX_POINTS {
                assert!(
                    !(*shared).points[i].status,
                    "Point {} should be broken",
                    i
                );
            }

            cleanup_shared_memory(shared);
        }
    }

    #[test]
    fn test_more_broken_points_than_max() {
        unsafe {
            let shared = create_shared_memory(MAX_POINTS + 10);

            let broken_count = (*shared)
                .points
                .iter()
                .filter(|point| !point.status)
                .count();

            assert_eq!(broken_count, MAX_POINTS);

            cleanup_shared_memory(shared);
        }
    }

    #[test]
    fn test_processes_initialization() {
        unsafe {
            let shared = create_shared_memory(0);

            for i in 0..MAX_PROCESSES {
                let process = &(*shared).processes[i];

                assert_eq!(process.id, [0; ID_LEN]);
                assert_eq!(process.color, [0; COLOR_LEN]);
                assert_eq!(process.point, 0);
                assert_eq!(process.next_point, 0);
                assert_eq!(process.count_me, 0);
                assert_eq!(process.count, 0);
                assert_eq!(process.broken_count, 0);
                assert_eq!(process.moves_count, 0);
            }

            cleanup_shared_memory(shared);
        }
    }

    #[test]
    fn test_mutex_lock_unlock() {
        unsafe {
            let shared = create_shared_memory(0);

            let lock_result =
                pthread_mutex_lock(&mut (*shared).mutex);

            assert_eq!(lock_result, 0);

            let unlock_result =
                pthread_mutex_unlock(&mut (*shared).mutex);

            assert_eq!(unlock_result, 0);

            cleanup_shared_memory(shared);
        }
    }

    #[test]
    fn test_zero_broken_points() {
        unsafe {
            let shared = create_shared_memory(0);

            let broken_count = (*shared)
                .points
                .iter()
                .filter(|point| !point.status)
                .count();

            assert_eq!(broken_count, 0);

            cleanup_shared_memory(shared);
        }
    }
}