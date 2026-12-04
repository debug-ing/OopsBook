#[macro_export]
macro_rules! print_state_color {
    ($world:expr) => {{
        let world = match $world.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        };

        // let processes = world.get_all_processes();
        let processes =  world.processes
            .read()
            .unwrap().clone();

        let gray_points = [19, 18, 17, 26, 25, 24, 33, 32, 31];
        let gray_bg = "\x1b[48;5;240m";
        let reset = $crate::colors::RESET;

        print!("\x1B[2J\x1B[H");

        for row in 0..7 {
            for col in 0..7 {
                let id = row * 7 + col + 1;

                let Some(point) = world.points.get(&id) else {
                    print!("? ");
                    continue;
                };

                let bg = if gray_points.contains(&id) {
                    gray_bg
                } else {
                    ""
                };

                if let Some(process_id) = &point.process_id {
                    let process = processes.iter().find(|p| p.id == *process_id);

                    if let Some(process) = process {
                        print!("{}{}P{} ", bg, process.color, reset);
                    } else {
                        print!("{}{}{} ", bg, process_id, reset);
                    }
                } else if !point.status {
                    print!("{}{}X{} ", bg, $crate::colors::RED, reset);
                } else {
                    print!("{}{}0{} ", bg, $crate::colors::WHITE, reset);
                }
            }

            println!();
        }

        for p in &processes {
            println!("NAME: {}  BROKEN: {}/{} MOVES: {}", p.id, p.broken_count, p.broken_count - p.count, p.moves_count);
        }
        std::io::Write::flush(&mut std::io::stdout()).unwrap();
    }};
}
