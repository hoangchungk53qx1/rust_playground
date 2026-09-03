//! Chương 11 — Đa luồng: thread, channel, Mutex, Arc.
//!
//! Điểm mạnh của Rust: "fearless concurrency" — data race bị chặn ngay lúc
//! biên dịch nhờ ownership + hai trait `Send` / `Sync`.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::thread;
use std::time::Duration;

pub fn run() {
    // 1. Tạo thread và join để chờ kết quả.
    let handles: Vec<_> = (1..=3)
        .map(|i| {
            thread::spawn(move || {
                thread::sleep(Duration::from_millis(10 * i));
                format!("thread {i} xong")
            })
        })
        .collect();

    for h in handles {
        println!("{}", h.join().expect("thread không panic"));
    }

    // 2. Channel (mpsc): nhiều người gửi, một người nhận.
    let (tx, rx) = mpsc::channel();
    for worker in 0..3 {
        let tx = tx.clone(); // mỗi thread một đầu gửi riêng
        thread::spawn(move || {
            for job in 0..2 {
                tx.send(format!("thợ {worker} -> việc {job}"))
                    .expect("receiver còn sống");
            }
        });
    }
    drop(tx); // bỏ đầu gửi gốc, nếu không vòng lặp dưới sẽ chờ mãi

    let mut received: Vec<String> = rx.iter().collect(); // lặp đến khi mọi sender đóng
    received.sort();
    println!("nhận qua channel: {:?}", received);

    // 3. Arc<Mutex<T>>: chia sẻ trạng thái sửa được giữa các thread.
    //    Arc = Rc an toàn đa luồng; Mutex = khoá độc quyền khi ghi.
    let counter = Arc::new(Mutex::new(0));
    let mut handles = Vec::new();
    for _ in 0..8 {
        let counter = Arc::clone(&counter);
        handles.push(thread::spawn(move || {
            for _ in 0..1000 {
                let mut guard = counter.lock().expect("mutex không bị poison");
                *guard += 1;
            } // guard drop -> tự mở khoá
        }));
    }
    for h in handles {
        h.join().expect("thread không panic");
    }
    println!(
        "đếm bằng Mutex (8 thread × 1000) = {}",
        counter.lock().unwrap()
    );

    // 4. Atomic — nhanh hơn Mutex cho biến đơn giản.
    let atomic = Arc::new(AtomicUsize::new(0));
    let handles: Vec<_> = (0..8)
        .map(|_| {
            let atomic = Arc::clone(&atomic);
            thread::spawn(move || {
                for _ in 0..1000 {
                    atomic.fetch_add(1, Ordering::Relaxed);
                }
            })
        })
        .collect();
    for h in handles {
        h.join().unwrap();
    }
    println!(
        "đếm bằng Atomic                  = {}",
        atomic.load(Ordering::SeqCst)
    );

    // 5. Scoped thread: mượn dữ liệu stack mà không cần Arc/clone.
    let data = vec![1, 2, 3, 4, 5, 6, 7, 8];
    let total = parallel_sum(&data, 4);
    println!("tổng song song {:?} = {total}", data);
}

/// Chia mảng thành `parts` phần, mỗi thread cộng một phần rồi gộp lại.
pub fn parallel_sum(data: &[i64], parts: usize) -> i64 {
    if data.is_empty() {
        return 0;
    }
    let chunk_size = data.len().div_ceil(parts.max(1));

    thread::scope(|s| {
        let handles: Vec<_> = data
            .chunks(chunk_size)
            .map(|chunk| s.spawn(move || chunk.iter().sum::<i64>()))
            .collect();
        handles
            .into_iter()
            .map(|h| h.join().expect("thread không panic"))
            .sum()
    })
}

/// Chạy riêng file này: rustc --edition 2024 <file> -o /tmp/ch && /tmp/ch
#[allow(dead_code)]
fn main() {
    run();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parallel_sum() {
        assert_eq!(parallel_sum(&[1, 2, 3, 4, 5], 2), 15);
        assert_eq!(parallel_sum(&[], 4), 0);
        assert_eq!(parallel_sum(&[7], 4), 7);
    }

    #[test]
    fn test_mutex_counter() {
        let c = Arc::new(Mutex::new(0));
        let handles: Vec<_> = (0..4)
            .map(|_| {
                let c = Arc::clone(&c);
                thread::spawn(move || *c.lock().unwrap() += 1)
            })
            .collect();
        for h in handles {
            h.join().unwrap();
        }
        assert_eq!(*c.lock().unwrap(), 4);
    }
}
