use std::{print, println};

use house_rapair_rust::shared_memory::{SharedMemory, create_shared_memory,MAX_PROCESSES};
use house_rapair_rust::dynamic_barrier_process::DynamicBarrier;
use libc::*;
use clap::Parser;


#[derive(Parser)]
struct Args {
    #[arg(short, long, default_value_t = 12)]
    size: usize,

    #[arg(short = 'v', long = "verbose", default_value_t = false)]
    verbose: bool,
}


pub fn print_state_color(shared: *mut SharedMemory) {
    unsafe {
        if shared.is_null() {
            return;
        }

        let gray_points = [19, 18, 17, 26, 25, 24, 33, 32, 31];
        let gray_bg = "\x1b[48;5;240m";
        let reset = house_rapair_rust::colors::RESET;

        print!("\x1B[2J\x1B[H");

        // Print board
        for row in 0..7 {
            for col in 0..7 {
                let id = row * 7 + col;

                let point = &(*shared).points[id];

                let bg = if gray_points.contains(&(id + 1)) {
                    gray_bg
                } else {
                    ""
                };

                if point.owner >= 0
                    && (point.owner as usize) < MAX_PROCESSES
                {
                    let process =
                        &(*shared).processes[point.owner as usize];

                    let color_name: &str = std::str::from_utf8(&process.color)
                        .unwrap_or("white")
                        .trim_end_matches('\0');

                    let color = match color_name {
                        "red" => house_rapair_rust::colors::RED,
                        "green" => house_rapair_rust::colors::GREEN,
                        "yellow" => house_rapair_rust::colors::YELLOW,
                        "blue" => house_rapair_rust::colors::BLUE,
                        "white" => house_rapair_rust::colors::WHITE,
                        _ => house_rapair_rust::colors::WHITE,
                    };

                    print!("{}{}P{} ", bg, color, reset);

                } else if !point.status {
                    print!(
                        "{}{}X{} ",
                        bg,
                        house_rapair_rust::colors::RED,
                        reset
                    );

                } else {
                    print!(
                        "{}{}0{} ",
                        bg,
                        house_rapair_rust::colors::WHITE,
                        reset
                    );
                }
            }

            println!();
        }
        // print process information
        for i in 0..MAX_PROCESSES {
            let process = &(*shared).processes[i];
            println!(
                "NAME: {}  BROKEN: {}/{} MOVES: {}",
                std::str::from_utf8(&process.id)
                    .unwrap_or("unknown")
                    .trim_end_matches('\0'),
                process.broken_count,
                process.broken_count - process.count,
                process.moves_count
            );
        }

        std::io::Write::flush(&mut std::io::stdout()).unwrap();        
    }
}

fn create_shared_barrier(count: u32) -> *mut DynamicBarrier {
    unsafe {
        let ptr = libc::mmap(
            std::ptr::null_mut(),
            std::mem::size_of::<DynamicBarrier>(),
            libc::PROT_READ | libc::PROT_WRITE,
            libc::MAP_SHARED | libc::MAP_ANONYMOUS,
            -1,
            0,
        );

        assert_ne!(ptr, libc::MAP_FAILED);

        let barrier = ptr as *mut DynamicBarrier;

        barrier.write(DynamicBarrier::new(count));

        barrier
    }
}

fn main() {
    let args = Args::parse();
    unsafe {
        // print!("000----");
        let shared = create_shared_memory(args.size);
        (*shared).register_process(0, "p1", "red", 0, -1, 0, args.size, args.size, 0);
        (*shared).register_process(1, "p2", "blue", 6, -1, 0, args.size, args.size, 0);
        (*shared).register_process(2, "p3", "green", 42, -1, 0, args.size, args.size, 0);
        (*shared).register_process(3, "p4", "yellow", 48, -1, 0, args.size, args.size, 0);
        let process_count = (*shared).len_process_in_world() as u32;
        let barrier = create_shared_barrier(process_count);
        
        for i in 0..process_count {
            let pid = libc::fork();
            assert!(pid >= 0);
            if pid == 0 {
                let barrier = &*barrier;
                let index = i as usize;

                let mut finished =
                    (*shared).processes[index].count == 0;

                loop {
                    barrier.wait();
                    let was_finished = finished;
                    if !finished {
                        finished = (*shared).processes[index]
                            .process(&mut (*shared).points, index);
                    }
                    barrier.wait();
                    if !was_finished {
                        let process = &mut (*shared).processes[index];

                        process.add_move();

                        if !finished {
                            process.select_next_point_with_path();
                        }
                    }
                    if was_finished {
                        barrier.update_count(barrier.get_count()-1);
                        libc::_exit(0);
                    }
                    std::thread::sleep(
                        std::time::Duration::from_millis(500)
                    );
                }
            }
        }
        
        
        let _logger = if args.verbose {
            let logger_shared = shared as usize;

            Some(std::thread::spawn(move || {
                let shared: *mut SharedMemory =
                    logger_shared as *mut SharedMemory;

                loop {
                    print_state_color(shared);

                    std::thread::sleep(
                        std::time::Duration::from_millis(500)
                    );
                }
            }))
        } else {
            None
        };
        
        // Parent waits for children
        for _ in 0..process_count {
            let mut status = 0;
            libc::wait(&mut status);
        }

        
        libc::munmap(
            barrier as *mut libc::c_void,
            std::mem::size_of::<DynamicBarrier>(),
        );
        // after all done print final state
        if args.verbose {
            print_state_color(shared);
        }
        

    }
}