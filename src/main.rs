use house_rapair_rust::shared_memory::{SharedMemory, create_shared_memory,MAX_PROCESSES};
use libc::*;
use clap::Parser;


#[derive(Parser)]
struct Args {
    #[arg(short, long, default_value_t = 12)]
    size: usize,
}


pub fn print_state_color(shared: *mut SharedMemory) {
    unsafe {
        if shared.is_null() {
            return;
        }
        pthread_mutex_lock(&mut (*shared).mutex);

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

        // TODO: Print process information
        std::io::Write::flush(&mut std::io::stdout()).unwrap();
        
        pthread_mutex_unlock(&mut (*shared).mutex);
    }
}

fn main() {
    let args = Args::parse();
    unsafe {
        let shared = create_shared_memory(args.size);
        (*shared).register_process(0, "P1", "red", 0, -1, 0, 0, args.size, 0);
        (*shared).register_process(1, "P2", "blue", 6, -1, 0, 0, args.size, 0);
        (*shared).register_process(2, "P3", "green", 42, -1, 0, 0, args.size, 0);
        (*shared).register_process(3, "P4", "yellow", 48, -1, 0, 0, args.size, 0);
        print_state_color(shared);
    }
}