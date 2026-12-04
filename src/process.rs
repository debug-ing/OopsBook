use std::collections::HashMap;

pub const CENTER_PATH: [i32; 9] = [17, 18, 19, 26, 25, 24, 31, 32, 33];

#[derive(Clone)]
pub struct Process {
    pub id: String,
    pub color: String,
    pub point: i32,
    pub next_point: i32,
    pub count_me: usize,
    pub count: usize,
    pub broken_count: usize,
    pub moves_count: i32,
    pub visited_points: HashMap<i32, bool>,
}

impl Process {
    pub fn new(id: &str, color: &str, point: i32, c: usize) -> Self {
        let mut visited_points = HashMap::new();
        visited_points.insert(point, true);

        Self {
            id: id.to_string(),
            color: color.to_string(),
            point,
            next_point: 0,
            count: c,
            count_me: 0,
            broken_count: c,
            moves_count: 0,
            visited_points,
        }
    }
}

impl Process {
    pub fn select_next_point_with_path(&mut self) {
        if !self.is_center_point() {
            self.next_point = self.get_next_point(self.point).unwrap_or(self.point);
        } else {
            self.next_point = self.get_next_center_point().unwrap();
        }
    }
    pub fn get_center_paths(&self) -> HashMap<String, [i32; 9]> {
        HashMap::from([
            ("p1".to_string(), [17, 18, 19, 26, 33, 32, 31, 24, 17]),
            ("p2".to_string(), [19, 26, 33, 32, 31, 24, 25, 18, 19]),
            ("p3".to_string(), [31, 24, 17, 18, 25, 26, 33, 32, 31]),
            ("p4".to_string(), [33, 32, 25, 24, 17, 18, 19, 26, 33]),
        ])
    }
    pub fn get_process_path(&self) -> Vec<i32> {
        match self.id.as_str() {
            "p1" => vec![1, 2, 3, 4, 11, 10, 9, 8, 15, 16, 17],
            "p2" => vec![7, 6, 5, 12, 13, 14, 21, 28, 27, 20, 19],
            "p3" => vec![43, 36, 29, 22, 23, 30, 37, 44, 45, 38, 31],
            "p4" => vec![49, 48, 47, 46, 39, 40, 41, 42, 35, 34, 33],
            _ => vec![],
        }
    }

    pub fn get_next_point(&self, current: i32) -> Option<i32> {
        let path = self.get_process_path();
        let index = path.iter().position(|&point| point == current)?;
        path.get(index + 1).copied()
    }
    pub fn add_move(&mut self) {
        self.moves_count += 1;
    }
    pub fn get_next_center_point(&self) -> Option<i32> {
        let paths = self.get_center_paths();
        let path = paths.get(&self.id)?;
        let index = path.iter().position(|&p| p == self.point)?;
        Some(path[(index + 1) % path.len()])
    }
    pub fn is_center_point(&mut self) -> bool {
        CENTER_PATH.contains(&self.point)
    }
    pub fn check_is_finish(&mut self) -> bool {
        return self.count == 0;
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    fn create_process(id: &str, point: i32) -> Process {
        Process::new(id, "red", point, 5)
    }

    #[test]
    fn test_new_process() {
        let process = create_process("p1", 1);

        assert_eq!(process.id, "p1");
        assert_eq!(process.color, "red");
        assert_eq!(process.point, 1);
        assert_eq!(process.next_point, 0);
        assert_eq!(process.count, 5);
        assert_eq!(process.count_me, 0);
        assert_eq!(process.broken_count, 5);
        assert_eq!(process.moves_count, 0);
        assert_eq!(process.visited_points.get(&1), Some(&true));
    }

    #[test]
    fn test_new_process_visited_points() {
        let process = create_process("p1", 10);
        assert_eq!(process.visited_points.len(), 1);
        assert_eq!(process.visited_points.get(&10), Some(&true));
    }

    #[test]
    fn test_get_process_path_p1() {
        let process = create_process("p1", 1);
        assert_eq!(
            process.get_process_path(),
            vec![1, 2, 3, 4, 11, 10, 9, 8, 15, 16, 17]
        );
    }

    #[test]
    fn test_get_process_path_p2() {
        let process = create_process("p2", 7);
        assert_eq!(
            process.get_process_path(),
            vec![7, 6, 5, 12, 13, 14, 21, 28, 27, 20, 19]
        );
    }

    #[test]
    fn test_get_process_path_p3() {
        let process = create_process("p3", 43);
        assert_eq!(
            process.get_process_path(),
            vec![43, 36, 29, 22, 23, 30, 37, 44, 45, 38, 31]
        );
    }

    #[test]
    fn test_get_process_path_p4() {
        let process = create_process("p4", 49);
        assert_eq!(
            process.get_process_path(),
            vec![49, 48, 47, 46, 39, 40, 41, 42, 35, 34, 33]
        );
    }

    #[test]
    fn test_get_process_path_invalid_id() {
        let process = create_process("p5", 1);
        assert!(process.get_process_path().is_empty());
    }

    #[test]
    fn test_get_next_point() {
        let process = create_process("p1", 1);
        assert_eq!(process.get_next_point(1), Some(2));
        assert_eq!(process.get_next_point(2), Some(3));
        assert_eq!(process.get_next_point(3), Some(4));
    }

    #[test]
    fn test_get_next_point_last_position() {
        let process = create_process("p1", 1);
        assert_eq!(process.get_next_point(17), None);
    }

    #[test]
    fn test_get_next_point_invalid_position() {
        let process = create_process("p1", 1);
        assert_eq!(process.get_next_point(50), None);
    }

    #[test]
    fn test_add_move() {
        let mut process = create_process("p1", 1);

        process.add_move();

        assert_eq!(process.moves_count, 1);

        process.add_move();
        process.add_move();

        assert_eq!(process.moves_count, 3);
    }

    #[test]
    fn test_get_center_paths() {
        let process = create_process("p1", 17);
        let paths = process.get_center_paths();
        assert_eq!(paths.len(), 4);
        assert_eq!(
            paths.get("p1").unwrap(),
            &[17, 18, 19, 26, 33, 32, 31, 24, 17]
        );
        assert_eq!(
            paths.get("p2").unwrap(),
            &[19, 26, 33, 32, 31, 24, 25, 18, 19]
        );
        assert_eq!(
            paths.get("p3").unwrap(),
            &[31, 24, 17, 18, 25, 26, 33, 32, 31]
        );
        assert_eq!(
            paths.get("p4").unwrap(),
            &[33, 32, 25, 24, 17, 18, 19, 26, 33]
        );
    }

    #[test]
    fn test_get_next_center_point() {
        let process = create_process("p1", 17);
        assert_eq!(process.get_next_center_point(), Some(18));
    }

    #[test]
    fn test_get_next_center_point_middle() {
        let process = create_process("p1", 19);
        assert_eq!(process.get_next_center_point(), Some(26));
    }

    #[test]
    fn test_get_next_center_point_last() {
        let process = create_process("p1", 17);
        let mut process = process;
        process.point = 17;
        process.point = 17;
        assert_eq!(process.get_next_center_point(), Some(18));
    }

    #[test]
    fn test_get_next_center_point_invalid_id() {
        let process = create_process("p5", 17);
        assert_eq!(process.get_next_center_point(), None);
    }

    #[test]
    fn test_get_next_center_point_invalid_position() {
        let process = create_process("p1", 1);
        assert_eq!(process.get_next_center_point(), None);
    }

    #[test]
    fn test_is_center_point() {
        let mut process = create_process("p1", 17);
        assert!(process.is_center_point());
        process.point = 25;
        assert!(process.is_center_point());
    }

    #[test]
    fn test_is_not_center_point() {
        let mut process = create_process("p1", 1);
        assert!(!process.is_center_point());
        process.point = 10;
        assert!(!process.is_center_point());
    }

    #[test]
    fn test_check_is_finish() {
        let mut process = create_process("p1", 1);
        assert!(!process.check_is_finish());
        process.count = 0;
        assert!(process.check_is_finish());
    }

    #[test]
    fn test_select_next_point_with_path() {
        let mut process = create_process("p1", 1);
        process.select_next_point_with_path();
        assert_eq!(process.next_point, 2);
    }

    #[test]
    fn test_select_next_center_point_with_path() {
        let mut process = create_process("p1", 17);
        process.select_next_point_with_path();
        assert_eq!(process.next_point, 18);
    }

    #[test]
    fn test_select_next_point_invalid_position() {
        let mut process = create_process("p1", 50);
        process.select_next_point_with_path();
        assert_eq!(process.next_point, 50);
    }

    #[test]
    fn test_clone_process() {
        let process = create_process("p1", 1);
        let cloned = process.clone();
        assert_eq!(cloned.id, process.id);
        assert_eq!(cloned.color, process.color);
        assert_eq!(cloned.point, process.point);
        assert_eq!(cloned.count, process.count);
        assert_eq!(cloned.visited_points, process.visited_points);
    }
}
