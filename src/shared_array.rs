
use libc::*;
use std::mem::size_of;
use std::ptr;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedArray {
    pub offset: usize,
    pub len: usize,
    pub capacity: usize,
}

impl SharedArray {
    pub fn new() -> Self {
        Self {
            offset: 0,
            len: 0,
            capacity: 0,
        }
    }

    pub fn push(
        &mut self,
        shared_base: *mut u8,
        value: i32,
    ) -> bool {
        unsafe {
            if self.len == self.capacity {
                let new_capacity = if self.capacity == 0 {
                    4
                } else {
                    self.capacity * 2
                };

                let new_size = new_capacity * size_of::<i32>();

                let new_ptr = mmap(
                    ptr::null_mut(),
                    new_size,
                    PROT_READ | PROT_WRITE,
                    MAP_SHARED | MAP_ANONYMOUS,
                    -1,
                    0,
                );

                if new_ptr == MAP_FAILED {
                    return false;
                }

                let new_offset =
                    (new_ptr as usize)
                    .wrapping_sub(shared_base as usize);

                if self.len > 0 {
                    let old_ptr =
                        shared_base.add(self.offset) as *mut i32;

                    ptr::copy_nonoverlapping(
                        old_ptr,
                        new_ptr as *mut i32,
                        self.len,
                    );
                }

                self.offset = new_offset;
                self.capacity = new_capacity;
            }

            let data =
                shared_base.add(self.offset) as *mut i32;

            *data.add(self.len) = value;
            self.len += 1;

            true
        }
    }

    pub fn contains(
        &self,
        shared_base: *mut u8,
        value: i32,
    ) -> bool {
        unsafe {
            let data =
                shared_base.add(self.offset) as *const i32;

            for i in 0..self.len {
                if *data.add(i) == value {
                    return true;
                }
            }

            false
        }
    }

    pub fn get(
        &self,
        shared_base: *mut u8,
        index: usize,
    ) -> Option<i32> {
        if index >= self.len {
            return None;
        }

        unsafe {
            let data =
                shared_base.add(self.offset) as *const i32;

            Some(*data.add(index))
        }
    }
}



#[cfg(test)]
mod tests {
    use super::*;
    use std::ptr;

    struct TestMemory {
        base: *mut u8,
        size: usize,
    }

    impl TestMemory {
        fn new(size: usize) -> Self {
            unsafe {
                let base = mmap(
                    ptr::null_mut(),
                    size,
                    PROT_READ | PROT_WRITE,
                    MAP_SHARED | MAP_ANONYMOUS,
                    -1,
                    0,
                );

                assert_ne!(base, MAP_FAILED);

                Self {
                    base: base as *mut u8,
                    size,
                }
            }
        }
    }

    impl Drop for TestMemory {
        fn drop(&mut self) {
            unsafe {
                munmap(self.base as *mut _, self.size);
            }
        }
    }

    #[test]
    fn test_new_array() {
        let array = SharedArray::new();

        assert_eq!(array.offset, 0);
        assert_eq!(array.len, 0);
        assert_eq!(array.capacity, 0);
    }

    #[test]
    fn test_push_single_value() {
        let memory = TestMemory::new(1024 * 1024);
        let mut array = SharedArray::new();

        assert!(array.push(memory.base, 10));

        assert_eq!(array.len, 1);
        assert_eq!(array.get(memory.base, 0), Some(10));
    }

    #[test]
    fn test_push_multiple_values() {
        let memory = TestMemory::new(1024 * 1024);
        let mut array = SharedArray::new();

        assert!(array.push(memory.base, 10));
        assert!(array.push(memory.base, 20));
        assert!(array.push(memory.base, 30));

        assert_eq!(array.len, 3);

        assert_eq!(array.get(memory.base, 0), Some(10));
        assert_eq!(array.get(memory.base, 1), Some(20));
        assert_eq!(array.get(memory.base, 2), Some(30));
    }

    #[test]
    fn test_contains_existing_value() {
        let memory = TestMemory::new(1024 * 1024);
        let mut array = SharedArray::new();

        array.push(memory.base, 100);

        assert!(array.contains(memory.base, 100));
    }

    #[test]
    fn test_contains_missing_value() {
        let memory = TestMemory::new(1024 * 1024);
        let mut array = SharedArray::new();

        array.push(memory.base, 100);

        assert!(!array.contains(memory.base, 200));
    }

    #[test]
    fn test_get_invalid_index() {
        let memory = TestMemory::new(1024 * 1024);
        let array = SharedArray::new();

        assert_eq!(array.get(memory.base, 0), None);
        assert_eq!(array.get(memory.base, 10), None);
    }

    #[test]
    fn test_capacity_growth() {
        let memory = TestMemory::new(1024 * 1024);
        let mut array = SharedArray::new();

        for i in 0..4 {
            assert!(array.push(memory.base, i));
        }

        assert_eq!(array.len, 4);
        assert_eq!(array.capacity, 4);

        assert!(array.push(memory.base, 4));

        assert_eq!(array.len, 5);
        assert_eq!(array.capacity, 8);

        for i in 0..5 {
            assert_eq!(array.get(memory.base, i), Some(i as i32));
        }
    }

   #[test]
    fn test_multiple_capacity_growth() {
        let memory = TestMemory::new(1024 * 1024);
        let mut array = SharedArray::new();

        for i in 0i32..20 {
            assert!(array.push(memory.base, i));
        }

        assert_eq!(array.len, 20);
        assert_eq!(array.capacity, 32);

        for i in 0usize..20 {
            assert_eq!(array.get(memory.base, i), Some(i as i32));
        }
    }

    #[test]
    fn test_duplicate_values() {
        let memory = TestMemory::new(1024 * 1024);
        let mut array = SharedArray::new();

        array.push(memory.base, 10);
        array.push(memory.base, 10);
        array.push(memory.base, 20);

        assert_eq!(array.len, 3);
        assert!(array.contains(memory.base, 10));
        assert_eq!(array.get(memory.base, 0), Some(10));
        assert_eq!(array.get(memory.base, 1), Some(10));
    }

    #[test]
    fn test_negative_values() {
        let memory = TestMemory::new(1024 * 1024);
        let mut array = SharedArray::new();

        assert!(array.push(memory.base, -10));
        assert!(array.push(memory.base, -20));

        assert!(array.contains(memory.base, -10));
        assert_eq!(array.get(memory.base, 1), Some(-20));
    }

    #[test]
    fn test_zero_value() {
        let memory = TestMemory::new(1024 * 1024);
        let mut array = SharedArray::new();

        assert!(array.push(memory.base, 0));

        assert!(array.contains(memory.base, 0));
        assert_eq!(array.get(memory.base, 0), Some(0));
    }
}
