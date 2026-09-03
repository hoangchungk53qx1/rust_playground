//! Chương 2 — Điều khiển luồng: if, loop, while, for, match.

pub fn run() {
    // 1. `if` là biểu thức -> gán được vào biến.
    let n = 7;
    let parity = if n % 2 == 0 { "chẵn" } else { "lẻ" };
    println!("{n} là số {parity}");

    // 2. `loop` + `break <giá trị>`: vòng lặp trả về giá trị.
    let mut counter = 0;
    let result = loop {
        counter += 1;
        if counter == 10 {
            break counter * 2; // break kèm giá trị
        }
    };
    println!("loop trả về: {result}");

    // 3. Nhãn vòng lặp ('outer) để break/continue đúng vòng mình muốn.
    let mut found = None;
    'outer: for i in 1..=5 {
        for j in 1..=5 {
            if i * j == 12 {
                found = Some((i, j));
                break 'outer; // thoát hẳn vòng ngoài
            }
        }
    }
    println!("cặp (i, j) đầu tiên có i*j == 12: {:?}", found);

    // 4. `while` và `while let`.
    let mut stack = vec![1, 2, 3];
    while let Some(top) = stack.pop() {
        println!("pop được: {top}");
    }

    // 5. `for` trên range và trên iterator.
    print!("đếm ngược: ");
    for i in (1..=5).rev() {
        print!("{i} ");
    }
    println!();

    let names = ["An", "Bình", "Chi"];
    for (i, name) in names.iter().enumerate() {
        println!("  #{i}: {name}");
    }

    // 6. `match` — phải phủ HẾT mọi trường hợp (exhaustive).
    for score in [10, 8, 6, 3] {
        println!("điểm {score} -> {}", grade(score));
    }

    // 7. match với tuple + guard (điều kiện `if` trong nhánh).
    for p in [(0, 0), (3, 0), (0, 4), (2, -5)] {
        println!("{:?} nằm ở {}", p, locate(p));
    }
}

/// `match` trên range, `_` là nhánh mặc định.
fn grade(score: u32) -> &'static str {
    match score {
        9..=10 => "giỏi",
        7..=8 => "khá",
        5..=6 => "trung bình",
        _ => "yếu",
    }
}

/// match trên tuple, có guard `if`.
fn locate(p: (i32, i32)) -> &'static str {
    match p {
        (0, 0) => "gốc tọa độ",
        (_, 0) => "trục hoành",
        (0, _) => "trục tung",
        (x, y) if x > 0 && y > 0 => "góc phần tư I",
        _ => "chỗ khác",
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
    fn test_grade() {
        assert_eq!(grade(10), "giỏi");
        assert_eq!(grade(7), "khá");
        assert_eq!(grade(0), "yếu");
    }

    #[test]
    fn test_locate() {
        assert_eq!(locate((0, 0)), "gốc tọa độ");
        assert_eq!(locate((1, 1)), "góc phần tư I");
        assert_eq!(locate((5, 0)), "trục hoành");
    }
}
