//! Chương 1 — Biến, kiểu dữ liệu, hàm.

pub fn run() {
    // 1. Mặc định biến là BẤT BIẾN (immutable).
    let x = 5;
    println!("x = {x}  (không đổi được nếu thiếu `mut`)");

    // Muốn đổi giá trị thì phải khai báo `mut`.
    let mut y = 10;
    y += 1;
    println!("y = {y}  (có `mut` nên gán lại được)");

    // 2. Shadowing: khai báo lại cùng tên, có thể đổi luôn KIỂU.
    let spaces = "   ";
    let spaces = spaces.len(); // &str -> usize
    println!("shadowing: spaces = {spaces} (giờ là số, không phải chuỗi)");

    // 3. Hằng số: luôn phải ghi kiểu, tính được lúc biên dịch.
    const MAX_POINTS: u32 = 100_000;
    println!("MAX_POINTS = {MAX_POINTS}");

    // 4. Kiểu số nguyên: i8..i128, u8..u128, isize/usize.
    let a: i32 = -42;
    let b: u8 = 255;
    println!("i32 = {a}, u8 = {b}, u8 max = {}", u8::MAX);

    // Tràn số: dùng checked_* / wrapping_* / saturating_* để xử lý tường minh.
    println!("255u8 + 1 -> checked: {:?}", b.checked_add(1));
    println!("255u8 + 1 -> saturating: {}", b.saturating_add(1));
    println!("255u8 + 1 -> wrapping: {}", b.wrapping_add(1));

    // 5. Số thực, bool, char (char là 4 byte, chứa được Unicode).
    let ratio = 2.5_f64;
    let ok = true;
    let letter = 'ệ';
    println!(
        "f64 = {ratio}, bool = {ok}, char = {letter} ({} byte)",
        std::mem::size_of::<char>()
    );

    // 6. Tuple và array.
    let point: (i32, i32, &str) = (3, 4, "gốc");
    println!("tuple = {:?}, phần tử đầu = {}", point, point.0);
    let (px, py, label) = point; // destructuring
    println!("destructure: px={px}, py={py}, label={label}");

    let numbers = [1, 2, 3, 4, 5]; // độ dài cố định, nằm trên stack
    println!(
        "array = {:?}, len = {}, slice [1..3] = {:?}",
        numbers,
        numbers.len(),
        &numbers[1..3]
    );

    // 7. Hàm: biểu thức cuối KHÔNG có dấu `;` chính là giá trị trả về.
    println!("add(2, 3) = {}", add(2, 3));
    println!("classify(0) = {}", classify(0));

    // 8. Khối lệnh cũng là biểu thức.
    let squared = {
        let t = 4;
        t * t // không có `;` -> đây là giá trị của khối
    };
    println!("squared = {squared} (giá trị của một block)");
}

/// Hàm có giá trị trả về: `-> i32`, dòng cuối không có `;`.
fn add(a: i32, b: i32) -> i32 {
    a + b
}

/// `if` là biểu thức nên gán thẳng vào biến được.
fn classify(n: i32) -> &'static str {
    if n > 0 {
        "dương"
    } else if n < 0 {
        "âm"
    } else {
        "không"
    }
}

/// Cho phép chạy riêng file này mà không cần cả crate:
///     rustc --edition 2024 src/chapters/c01_basics.rs -o /tmp/ch && /tmp/ch
/// Khi build cả dự án thì hàm này chỉ là một hàm bình thường, không phải điểm vào.
#[allow(dead_code)]
fn main() {
    run();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add() {
        assert_eq!(add(2, 3), 5);
        assert_eq!(add(-1, 1), 0);
    }

    #[test]
    fn test_classify() {
        assert_eq!(classify(5), "dương");
        assert_eq!(classify(-5), "âm");
        assert_eq!(classify(0), "không");
    }
}
