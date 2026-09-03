//! Chương 12 — Dự án nhỏ: quản lý công việc (to-do), ráp mọi thứ đã học.
//!
//! Dùng: struct + enum + Result + trait + iterator + HashMap.

use std::collections::HashMap;
use std::fmt;

pub fn run() {
    let mut manager = TaskManager::new();

    let id1 = manager.add("Học chương 1-4 Rust", Priority::High);
    let id2 = manager.add("Viết bài blog", Priority::Low);
    let id3 = manager.add("Ôn ownership", Priority::Medium);

    // Bản `add_checked` từ chối tiêu đề rỗng thay vì thêm bừa.
    println!(
        "thêm tiêu đề rỗng -> {:?}",
        manager.add_checked("   ", Priority::High)
    );

    println!("-- Danh sách ban đầu --");
    manager.print_all();

    manager.complete(id1).expect("id hợp lệ");
    match manager.complete(999) {
        Ok(_) => println!("không nên tới đây"),
        Err(e) => println!("\nLỗi mong đợi: {e}"),
    }

    manager.remove(id2).expect("id hợp lệ");

    println!("\n-- Sau khi hoàn thành #{id1} và xoá #{id2} --");
    manager.print_all();

    println!("\n-- Thống kê --");
    println!("tổng số việc     : {}", manager.count());
    println!("đã xong          : {}", manager.count_by(Status::Done));
    println!("còn phải làm     : {}", manager.count_by(Status::Todo));
    println!("theo mức độ      : {:?}", manager.priority_stats());
    println!(
        "việc ưu tiên nhất: {:?}",
        manager.most_urgent().map(|t| &t.title)
    );
    println!(
        "tìm 'rust'       : {:?}",
        manager
            .search("rust")
            .iter()
            .map(|t| t.id)
            .collect::<Vec<_>>()
    );

    let _ = id3;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Priority {
    Low,
    Medium,
    High,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Todo,
    Done,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Task {
    pub id: u32,
    pub title: String,
    pub priority: Priority,
    pub status: Status,
}

impl fmt::Display for Task {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mark = match self.status {
            Status::Done => "[x]",
            Status::Todo => "[ ]",
        };
        write!(
            f,
            "{mark} #{:<3} {:<28} ({:?})",
            self.id, self.title, self.priority
        )
    }
}

#[derive(Debug, PartialEq)]
pub enum TaskError {
    NotFound(u32),
    EmptyTitle,
}

impl fmt::Display for TaskError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TaskError::NotFound(id) => write!(f, "không tìm thấy việc #{id}"),
            TaskError::EmptyTitle => write!(f, "tiêu đề không được để trống"),
        }
    }
}

impl std::error::Error for TaskError {}

#[derive(Debug, Default)]
pub struct TaskManager {
    tasks: Vec<Task>,
    next_id: u32,
}

impl TaskManager {
    pub fn new() -> Self {
        Self {
            tasks: Vec::new(),
            next_id: 1,
        }
    }

    pub fn add(&mut self, title: &str, priority: Priority) -> u32 {
        let id = self.next_id;
        self.next_id += 1;
        self.tasks.push(Task {
            id,
            title: title.to_string(),
            priority,
            status: Status::Todo,
        });
        id
    }

    /// Bản có kiểm tra đầu vào — trả `Result` thay vì thêm bừa.
    pub fn add_checked(&mut self, title: &str, priority: Priority) -> Result<u32, TaskError> {
        if title.trim().is_empty() {
            return Err(TaskError::EmptyTitle);
        }
        Ok(self.add(title.trim(), priority))
    }

    pub fn complete(&mut self, id: u32) -> Result<&Task, TaskError> {
        let task = self
            .tasks
            .iter_mut()
            .find(|t| t.id == id)
            .ok_or(TaskError::NotFound(id))?;
        task.status = Status::Done;
        Ok(task)
    }

    pub fn remove(&mut self, id: u32) -> Result<Task, TaskError> {
        let index = self
            .tasks
            .iter()
            .position(|t| t.id == id)
            .ok_or(TaskError::NotFound(id))?;
        Ok(self.tasks.remove(index))
    }

    pub fn count(&self) -> usize {
        self.tasks.len()
    }

    pub fn count_by(&self, status: Status) -> usize {
        self.tasks.iter().filter(|t| t.status == status).count()
    }

    pub fn priority_stats(&self) -> Vec<(Priority, usize)> {
        let mut map: HashMap<Priority, usize> = HashMap::new();
        for t in &self.tasks {
            *map.entry(t.priority).or_insert(0) += 1;
        }
        let mut stats: Vec<_> = map.into_iter().collect();
        stats.sort_by(|a, b| b.0.cmp(&a.0)); // High -> Low
        stats
    }

    /// Việc chưa làm có mức độ cao nhất.
    pub fn most_urgent(&self) -> Option<&Task> {
        self.tasks
            .iter()
            .filter(|t| t.status == Status::Todo)
            .max_by_key(|t| t.priority)
    }

    /// Tìm không phân biệt hoa thường.
    pub fn search(&self, keyword: &str) -> Vec<&Task> {
        let needle = keyword.to_lowercase();
        self.tasks
            .iter()
            .filter(|t| t.title.to_lowercase().contains(&needle))
            .collect()
    }

    pub fn print_all(&self) {
        if self.tasks.is_empty() {
            println!("(chưa có việc nào)");
            return;
        }
        for t in &self.tasks {
            println!("{t}");
        }
    }
}

/// Chạy riêng file này: rustc --edition 2024 <file> -o /tmp/ch && /tmp/ch
#[allow(dead_code)]
fn main() {
    run();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> TaskManager {
        let mut m = TaskManager::new();
        m.add("Việc A", Priority::Low);
        m.add("Việc B", Priority::High);
        m.add("việc c", Priority::Medium);
        m
    }

    #[test]
    fn test_add_and_count() {
        let m = sample();
        assert_eq!(m.count(), 3);
        assert_eq!(m.count_by(Status::Todo), 3);
        assert_eq!(m.count_by(Status::Done), 0);
    }

    #[test]
    fn test_complete() {
        let mut m = sample();
        assert!(m.complete(1).is_ok());
        assert_eq!(m.count_by(Status::Done), 1);
        assert_eq!(m.complete(42), Err(TaskError::NotFound(42)));
    }

    #[test]
    fn test_remove() {
        let mut m = sample();
        assert_eq!(m.remove(2).unwrap().title, "Việc B");
        assert_eq!(m.count(), 2);
        assert_eq!(m.remove(2), Err(TaskError::NotFound(2)));
    }

    #[test]
    fn test_empty_title() {
        let mut m = TaskManager::new();
        assert_eq!(
            m.add_checked("   ", Priority::High),
            Err(TaskError::EmptyTitle)
        );
        assert!(m.add_checked("  ok  ", Priority::High).is_ok());
        assert_eq!(m.search("ok")[0].title, "ok"); // đã trim
    }

    #[test]
    fn test_most_urgent_and_search() {
        let mut m = sample();
        assert_eq!(m.most_urgent().unwrap().title, "Việc B");
        m.complete(2).unwrap();
        assert_eq!(m.most_urgent().unwrap().title, "việc c");
        assert_eq!(m.search("VIỆC").len(), 3); // không phân biệt hoa thường
        assert!(m.search("zzz").is_empty());
    }
}
