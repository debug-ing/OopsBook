use std::collections::HashMap;

pub struct Points {
    pub status: bool,
    pub process_id: Option<String>,
    pub notes: HashMap<String, usize>,
}

impl Points {
    pub fn open(&mut self, id: &str) {
        self.process_id = Some(id.to_string());
    }
    pub fn close(&mut self) {
        self.process_id = None;
    }
    pub fn check(&self, e: &str) -> (bool, bool) {
        if self.process_id.as_deref() != Some(e) {
            return (false, false);
        }
        (true, self.status)
    }
    pub fn do_repair(&mut self, _e: &str) -> bool {
        self.status = true;
        true
    }
    pub fn add_note(&mut self, process: &str, note: usize) {
        self.notes.insert(process.to_string(), note);
    }
    pub fn get_note(&self, process: &str) -> Option<&usize> {
        self.notes.get(process)
    }
    pub fn remove_note(&mut self, process: &str) {
        self.notes.remove(process);
    }
    pub fn sum_notes(&self) -> usize {
        self.notes.values().sum()
    }
    pub fn get_all_notes(&self) -> Vec<(String, usize)> {
        self.notes
            .iter()
            .map(|(process, note)| (process.clone(), *note))
            .collect()
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn create_points() -> Points {
        Points {
            status: false,
            process_id: None,
            notes: HashMap::new(),
        }
    }

    #[test]
    fn test_open() {
        let mut points = create_points();

        points.open("process_1");

        assert_eq!(points.process_id, Some("process_1".to_string()));
    }

    #[test]
    fn test_close() {
        let mut points = create_points();

        points.open("process_1");
        points.close();

        assert_eq!(points.process_id, None);
    }

    #[test]
    fn test_check_with_correct_process() {
        let mut points = create_points();

        points.open("process_1");

        assert_eq!(points.check("process_1"), (true, false));
    }

    #[test]
    fn test_check_with_wrong_process() {
        let mut points = create_points();

        points.open("process_1");

        assert_eq!(points.check("process_2"), (false, false));
    }

    #[test]
    fn test_check_status_true() {
        let mut points = create_points();

        points.open("process_1");
        points.status = true;

        assert_eq!(points.check("process_1"), (true, true));
    }

    #[test]
    fn test_do_repair() {
        let mut points = create_points();

        let result = points.do_repair("process_1");

        assert!(result);
        assert!(points.status);
    }

    #[test]
    fn test_add_note() {
        let mut points = create_points();

        points.add_note("process_1", 10);

        assert_eq!(points.get_note("process_1"), Some(&10));
    }

    #[test]
    fn test_get_note_not_found() {
        let points = create_points();

        assert_eq!(points.get_note("unknown"), None);
    }

    #[test]
    fn test_update_note() {
        let mut points = create_points();

        points.add_note("process_1", 10);
        points.add_note("process_1", 20);

        assert_eq!(points.get_note("process_1"), Some(&20));
        assert_eq!(points.sum_notes(), 20);
    }

    #[test]
    fn test_remove_note() {
        let mut points = create_points();

        points.add_note("process_1", 10);
        points.remove_note("process_1");

        assert_eq!(points.get_note("process_1"), None);
    }

    #[test]
    fn test_sum_notes() {
        let mut points = create_points();

        points.add_note("process_1", 10);
        points.add_note("process_2", 20);
        points.add_note("process_3", 30);

        assert_eq!(points.sum_notes(), 60);
    }

    #[test]
    fn test_sum_empty_notes() {
        let points = create_points();

        assert_eq!(points.sum_notes(), 0);
    }

    #[test]
    fn test_get_all_notes() {
        let mut points = create_points();

        points.add_note("process_1", 10);
        points.add_note("process_2", 20);

        let mut notes = points.get_all_notes();
        notes.sort_by(|a, b| a.0.cmp(&b.0));

        assert_eq!(
            notes,
            vec![
                ("process_1".to_string(), 10),
                ("process_2".to_string(), 20),
            ]
        );
    }

    #[test]
    fn test_get_all_notes_empty() {
        let points = create_points();

        assert!(points.get_all_notes().is_empty());
    }
}
