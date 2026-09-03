//! Chương 9 — Closure và iterator (phần "sướng tay" nhất của Rust).

pub fn run() {
    // ---------- Closure ----------
    // Closure có thể bắt biến từ môi trường xung quanh.
    let factor = 3;
    let multiply = |x: i32| x * factor; // bắt `factor` bằng tham chiếu
    println!("closure nhân 3: {}", multiply(7));

    // FnMut: closure sửa được biến bên ngoài.
    let mut counter = 0;
    let mut increment = || {
        counter += 1;
        counter
    };
    println!("FnMut: {} {} {}", increment(), increment(), increment());

    // FnOnce + `move`: closure lấy quyền sở hữu (cần khi đưa sang thread).
    let name = String::from("Rust");
    let greet = move || format!("Xin chào, {name}!");
    println!("move closure: {}", greet());

    // Closure là tham số của hàm.
    println!("apply_twice(5, +1) = {}", apply_twice(5, |x| x + 1));
    println!("apply_twice(5, *2) = {}", apply_twice(5, |x| x * 2));

    // ---------- Iterator ----------
    // Iterator LƯỜI (lazy): chỉ chạy khi gặp một adapter "tiêu thụ".
    let v = vec![1, 2, 3, 4, 5, 6, 7, 8, 9, 10];

    let even_squares: Vec<i32> = v.iter().filter(|&&x| x % 2 == 0).map(|&x| x * x).collect();
    println!("bình phương các số chẵn = {:?}", even_squares);

    println!("tổng      = {}", v.iter().sum::<i32>());
    println!("tích 5 số = {}", v.iter().take(5).product::<i32>());
    println!("lớn nhất  = {:?}", v.iter().max());
    println!("có số > 9? {}", v.iter().any(|&x| x > 9));
    println!("tất cả > 0? {}", v.iter().all(|&x| x > 0));
    println!("số đầu chia hết 7 = {:?}", v.iter().find(|&&x| x % 7 == 0));
    println!("vị trí của 4 = {:?}", v.iter().position(|&x| x == 4));

    let odd_sum: i32 = v.iter().filter(|x| *x % 2 == 1).sum();
    println!("tổng số lẻ = {odd_sum}");

    // fold: gộp dần về một giá trị (tổng quát của sum/product/collect).
    let joined = v.iter().take(4).fold(String::new(), |mut acc, x| {
        if !acc.is_empty() {
            acc.push('-');
        }
        acc.push_str(&x.to_string());
        acc
    });
    println!("fold nối chuỗi = {joined}");

    // zip, chain, rev, skip, step_by, chunks, windows.
    let names = ["An", "Bình", "Chi"];
    let ages = [20, 22, 21];
    let paired: Vec<String> = names
        .iter()
        .zip(ages.iter())
        .map(|(n, a)| format!("{n}({a})"))
        .collect();
    println!("zip = {:?}", paired);
    println!(
        "chain = {:?}",
        [1, 2].iter().chain([3, 4].iter()).collect::<Vec<_>>()
    );
    println!("step_by(3) = {:?}", (0..10).step_by(3).collect::<Vec<_>>());
    println!("windows(2) = {:?}", v[..4].windows(2).collect::<Vec<_>>());
    println!("chunks(3)  = {:?}", v[..7].chunks(3).collect::<Vec<_>>());

    // flat_map + flatten.
    let lines = ["hoc rust", "moi ngay"];
    let words: Vec<&str> = lines.iter().flat_map(|s| s.split(' ')).collect();
    println!("flat_map tách từ = {:?}", words);

    // sort_by_key / sort_by trên Vec.
    let mut people = vec![("Chi", 21), ("An", 20), ("Bình", 22)];
    people.sort_by_key(|&(_, age)| age);
    println!("sắp theo tuổi = {:?}", people);

    // Tự viết iterator (fibonacci vô hạn nhưng lazy).
    let fib: Vec<u64> = Fibonacci::new().take(10).collect();
    println!("10 số Fibonacci đầu = {:?}", fib);
    println!(
        "số Fib đầu tiên > 1000 = {:?}",
        Fibonacci::new().find(|&x| x > 1000)
    );
}

/// Nhận closure qua trait bound `Fn(i32) -> i32`.
fn apply_twice<F: Fn(i32) -> i32>(x: i32, f: F) -> i32 {
    f(f(x))
}

/// Iterator tự viết: chỉ cần cài `next`, mọi adapter khác có sẵn miễn phí.
struct Fibonacci {
    current: u64,
    next: u64,
}

impl Fibonacci {
    fn new() -> Self {
        Fibonacci {
            current: 0,
            next: 1,
        }
    }
}

impl Iterator for Fibonacci {
    type Item = u64;

    fn next(&mut self) -> Option<u64> {
        let current = self.current;
        let upcoming = self.current.checked_add(self.next)?; // dừng khi tràn u64
        self.current = self.next;
        self.next = upcoming;
        Some(current)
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

    #[test]
    fn test_apply_twice() {
        assert_eq!(apply_twice(3, |x| x + 1), 5);
        assert_eq!(apply_twice(3, |x| x * 3), 27);
    }

    #[test]
    fn test_fibonacci() {
        let f: Vec<u64> = Fibonacci::new().take(8).collect();
        assert_eq!(f, vec![0, 1, 1, 2, 3, 5, 8, 13]);
    }
}
