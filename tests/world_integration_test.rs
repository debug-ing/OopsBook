use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use house_rapair_rust::{
    colors, process::Process, world::World,
    world::new_default_world,
};

#[test]
fn should_repair_broken_cells() {
    let size: usize = 12;
    let processes = vec![
        Process::new("p1", colors::RED, 1, size),
        Process::new("p2", colors::BLUE, 7, size),
        Process::new("p3", colors::GREEN, 43, size),
        Process::new("p4", colors::YELLOW, 49, size),
    ];
    let world = Arc::new(Mutex::new(new_default_world(processes, 7, size)));
    thread::sleep(Duration::from_millis(500));
    World::start(Arc::clone(&world));
    thread::sleep(std::time::Duration::from_secs(2));
    let world = world.lock().unwrap();
    assert_eq!(world.broken_cells_count(), 0);
}

#[test]
fn should_not_repair_any_cells_when_no_broken_cells_exist() {
    let size: usize = 0;
    let processes = vec![
        Process::new("p1", colors::RED, 1, size),
        Process::new("p2", colors::BLUE, 7, size),
        Process::new("p3", colors::GREEN, 43, size),
        Process::new("p4", colors::YELLOW, 49, size),
    ];
    let world = Arc::new(Mutex::new(new_default_world(processes, 7, size)));
    thread::sleep(Duration::from_millis(500));
    World::start(Arc::clone(&world));
    thread::sleep(std::time::Duration::from_secs(2));
    let world = world.lock().unwrap();
    assert_eq!(world.broken_cells_count(), 0);
}
