use clap::Parser;
use house_rapair_rust::{
    colors, print_state_color, process::Process,
    world::new_default_world,world::World,
};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

#[derive(Parser)]
struct Args {
    #[arg(short, long, default_value_t = 12)]
    size: usize,
}
fn main() {
    let args = Args::parse();

    let processes = vec![
        Process::new("p1", colors::RED, 1, args.size),
        Process::new("p2", colors::BLUE, 7, args.size),
        Process::new("p3", colors::GREEN, 43, args.size),
        Process::new("p4", colors::YELLOW, 49, args.size),
    ];
    // let pm = Arc::new(ProcessManager::new(processes));
    let world = Arc::new(Mutex::new(new_default_world(processes, 7, args.size)));
    print_state_color!(world);
    thread::sleep(Duration::from_millis(500));
    World::start(Arc::clone(&world));
    thread::sleep(Duration::from_millis(500));
    print_state_color!(world);
}
