use std::thread;
use std::time::Duration;

#[test]
fn test_child_process_count() {
    let binary_path = env!("CARGO_BIN_EXE_house_rapair_rust");

    let child = std::process::Command::new(binary_path)
        .spawn()
        .expect("Failed to start program");

    let parent_pid = child.id() as libc::pid_t;

    thread::sleep(Duration::from_secs(2));

    let mut running_children = Vec::new();

    unsafe {
        // Find child processes using /proc
        let path = format!("/proc/{}/task/{}/children", parent_pid, parent_pid);

        let children = std::fs::read_to_string(path)
            .expect("Failed to read child processes");

        for pid in children.split_whitespace() {
            let pid: libc::pid_t = pid.parse().unwrap();

            // Check whether process is running
            let result = libc::kill(pid, 0);

            if result == 0 {
                running_children.push(pid);
            }
        }

        assert_eq!(
            running_children.len(),
            4,
            "Expected 4 running child processes, found {}",
            running_children.len()
        );

        // Kill children
        for pid in running_children {
            libc::kill(pid, libc::SIGKILL);
        }

        // Kill parent
        libc::kill(parent_pid, libc::SIGKILL);
    }
}


#[test]
fn test_all_processes_terminate() {
    let binary_path = env!("CARGO_BIN_EXE_house_rapair_rust");

    let mut child = std::process::Command::new(binary_path)
        .spawn()
        .expect("Failed to start program");

    let parent_pid = child.id() as libc::pid_t;

    thread::sleep(Duration::from_secs(2));

    let path = format!(
        "/proc/{}/task/{}/children",
        parent_pid,
        parent_pid
    );

    let children = std::fs::read_to_string(&path)
        .expect("Failed to read child processes");

    let child_pids: Vec<libc::pid_t> = children
        .split_whitespace()
        .map(|pid| pid.parse().unwrap())
        .collect();

    assert_eq!(
        child_pids.len(),
        4,
        "Expected 4 child processes, found {}",
        child_pids.len()
    );

    // Wait for parent to finish naturally
    let status = child
        .wait()
        .expect("Failed to wait for parent process");

    assert!(
        status.success(),
        "Parent process did not exit successfully"
    );

    // Check that children no longer exist
    unsafe {
        for pid in child_pids {
            let result = libc::kill(pid, 0);

            assert_eq!(
                result,
                -1,
                "Child process {} is still alive",
                pid
            );

            assert_eq!(
                *libc::__errno_location(),
                libc::ESRCH,
                "Child process {} still exists or cannot be checked",
                pid
            );
        }

        // Check parent process
        let result = libc::kill(parent_pid, 0);

        assert_eq!(
            result,
            -1,
            "Parent process is still alive"
        );

        assert_eq!(
            *libc::__errno_location(),
            libc::ESRCH,
            "Parent process still exists"
        );
    }
}