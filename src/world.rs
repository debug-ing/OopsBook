use crate::dynamic_barrier::DynamicBarrier;
use crate::point::Points;
use crate::process::Process;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, RwLock};
use std::thread;
use std::time::Duration;

pub struct World {
    pub points: HashMap<i32, Points>,
    pub processes: RwLock<Vec<Process>>,
}

impl<'a> World {
    pub fn new(points: HashMap<i32, Points>, processes: Vec<Process>) -> Self {
        Self {
            points,
            processes: RwLock::new(processes),
        }
    }

    pub fn update_process(&self, process: &Process) {
        let mut processes = self.processes.write().unwrap();
        if let Some(original) = processes.iter_mut().find(|p| p.id == process.id) {
            *original = process.clone();
        }
    }

    pub fn move_process(&mut self, process: &mut Process) {
        if let Some(point) = self.points.get_mut(&process.point) {
            if point.process_id.as_deref() == Some(&process.id) {
                point.process_id = None;
            }
        }
        if process.next_point == 0 {
        } else {
            process.point = process.next_point;
        }
        process.visited_points.insert(process.point, true);
        if let Some(point) = self.points.get_mut(&process.point) {
            point.process_id = Some(process.id.clone());
        }
    }

    pub fn broken_cells_count(&self) -> usize {
        self.points.values().filter(|point| !point.status).count()
    }
}

impl World {
    pub fn process(&mut self, process: &mut Process) -> bool {
        self.move_process(process);
        self.handle_point_visit(std::slice::from_mut(process));
        self.update_process(process);
        process.check_is_finish()
    }

    pub fn start(world: Arc<Mutex<Self>>) {
        let processes = world.lock().unwrap().processes.read().unwrap().clone();
        let count = processes.len();

        if count == 0 {
            return;
        }

        let mut handles = vec![];

        let sync = Arc::new(DynamicBarrier::new(count));
        for mut process in processes {
            let world = Arc::clone(&world);
            let sync = Arc::clone(&sync);
            let handle = thread::spawn(move || {
                if process.count == 0 {
                    return;
                }

                let mut finished = false;
                loop {
                    sync.wait();
                    if !finished {
                        if world.lock().unwrap().process(&mut process) {
                            finished = true;
                        }
                    }
                    sync.wait();
                    process.add_move();
                    if finished {
                        sync.update_count(sync.get_count() - 1);
                        return;
                    }

                    process.select_next_point_with_path();
                    crate::print_state_color!(world);
                    thread::sleep(Duration::from_millis(500));
                }
            });

            handles.push(handle);
        }

        for handle in handles {
            handle.join().unwrap();
        }
    }
}

impl World {
    pub fn handle_point_visit(&mut self, processes: &mut [Process]) {
        const NOTE_POINTS: [i32; 4] = [17, 19, 31, 33];

        for process in processes {
            let Some(point) = self.points.get_mut(&process.point) else {
                continue;
            };

            let (exists, status) = point.check(&process.id);

            if !exists {
                continue;
            }

            if !status && point.do_repair(&process.id) {
                process.count_me += 1;
                process.count -= 1;
            }

            if NOTE_POINTS.contains(&process.point) {
                point.add_note(&process.id, process.count_me);

                if point.sum_notes() == process.broken_count {
                    process.count = 0;
                } else {
                    // FIXME: fix count live
                }
            }
        }
    }
}

fn get_broken_points(broken_count: usize) -> Vec<i32> {
    if broken_count == 0 {
        Vec::new()
    } else {
        rand::seq::index::sample(
            &mut rand::rng(),
            49,
            broken_count.min(49),
        )
        .iter()
        .map(|n| (n + 1) as i32)
        .collect()
    }
}

pub fn new_default_world(processes: Vec<Process>, size: usize, broken_count: usize) -> World {
    let mut points = HashMap::with_capacity(size * size);
    let broken_points = get_broken_points(broken_count);
    for id in 1..=(size * size) as i32 {
        let status = !broken_points.contains(&id);

        points.insert(
            id,
            Points {
                status,
                process_id: None,
                notes: HashMap::new(),
            },
        );
    }

    for process in &processes {
        if let Some(point) = points.get_mut(&process.point) {
            point.process_id = Some(process.id.clone());
        }
    }

    World::new(points, processes)
}
