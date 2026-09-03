//! BÀI TẬP — làm phần `todo!()` rồi kiểm tra.
//!
//! Chạy thử:  cargo run -- ex 1     (in kết quả từng ca, chưa làm cũng không sập)
//! Chốt lại:  cargo test exercise_1       (nhớ xoá dòng `#[ignore]` của bài đó)

#![allow(dead_code, unused_variables)]

use std::panic::{self, AssertUnwindSafe};

/// Chạy thử một bài: `cargo run -- ex 3`
/// Bài chưa làm thì báo "chưa làm" thay vì crash.
pub fn run_exercise(n: u32) {
    println!("\n{}", "=".repeat(60));
    println!("BÀI TẬP {n}");
    println!("{}", "=".repeat(60));

    match n {
        1 => {
            check("count_primes(1)", || count_primes(1), 0);
            check("count_primes(10)", || count_primes(10), 4);
            check("count_primes(30)", || count_primes(30), 10);
        }
        2 => {
            check(
                "reverse_words(\"hoc rust moi ngay\")",
                || reverse_words("hoc rust moi ngay"),
                "ngay moi rust hoc".to_string(),
            );
            check(
                "reverse_words(\"mot\")",
                || reverse_words("mot"),
                "mot".to_string(),
            );
            check("reverse_words(\"\")", || reverse_words(""), String::new());
        }
        3 => {
            check(
                "first_unique_char(\"aabbc\")",
                || first_unique_char("aabbc"),
                Some('c'),
            );
            check(
                "first_unique_char(\"swiss\")",
                || first_unique_char("swiss"),
                Some('w'),
            );
            check(
                "first_unique_char(\"aabb\")",
                || first_unique_char("aabb"),
                None,
            );
            check("first_unique_char(\"\")", || first_unique_char(""), None);
        }
        4 => {
            check(
                "parse_list(\"1, 2,3\")",
                || parse_list("1, 2,3"),
                Ok(vec![1, 2, 3]),
            );
            check(
                "parse_list(\"1,x,3\").is_err()",
                || parse_list("1,x,3").is_err(),
                true,
            );
        }
        5 => {
            check(
                "sum_even_squares(&[1,2,3,4])",
                || sum_even_squares(&[1, 2, 3, 4]),
                20,
            );
            check("sum_even_squares(&[1,3])", || sum_even_squares(&[1, 3]), 0);
            check("sum_even_squares(&[])", || sum_even_squares(&[]), 0);
        }
        6 => {
            check(
                "merge_intervals([(1,3),(2,6),(8,10)])",
                || merge_intervals(vec![(1, 3), (2, 6), (8, 10)]),
                vec![(1, 6), (8, 10)],
            );
            check(
                "merge_intervals([(5,6),(1,2)])",
                || merge_intervals(vec![(5, 6), (1, 2)]),
                vec![(1, 2), (5, 6)],
            );
            check("merge_intervals([])", || merge_intervals(vec![]), vec![]);
        }
        7 => {
            println!(
                "Bài 7: impl `Perimeter` cho Circle và Triangle, bỏ comment trong test rồi chạy:"
            );
            println!("   cargo test exercise_7");
        }
        _ => eprintln!("Chỉ có bài 1..7."),
    }
}

/// Chạy một ca kiểm thử, bắt panic của `todo!()` để không làm sập chương trình.
fn check<T, F>(label: &str, f: F, expected: T)
where
    T: std::fmt::Debug + PartialEq,
    F: FnOnce() -> T,
{
    let old_hook = panic::take_hook();
    panic::set_hook(Box::new(|_| {})); // im lặng, tự in thông báo bên dưới
    let result = panic::catch_unwind(AssertUnwindSafe(f));
    panic::set_hook(old_hook);

    match result {
        Ok(v) if v == expected => println!("  ✓ {label} = {v:?}"),
        Ok(v) => println!("  ✗ {label} = {v:?}  (mong đợi {expected:?})"),
        Err(_) => println!("  … {label} — chưa làm (còn `todo!()`)"),
    }
}

// ---------------------------------------------------------------
// Bài 1 (chương 1-2): đếm số nguyên tố nhỏ hơn hoặc bằng n.
// ---------------------------------------------------------------
pub fn count_primes(n: u32) -> usize {
    todo!("duyệt 2..=n, với mỗi số kiểm tra chia hết cho 2..=sqrt(x)")
}

// ---------------------------------------------------------------
// Bài 2 (chương 4): đảo ngược thứ tự các từ trong câu.
//   "hoc rust moi ngay" -> "ngay moi rust hoc"
// ---------------------------------------------------------------
pub fn reverse_words(sentence: &str) -> String {
    todo!("split_whitespace + rev + join")
}

// ---------------------------------------------------------------
// Bài 3 (chương 6): tìm ký tự đầu tiên KHÔNG lặp lại trong chuỗi.
//   "aabbc" -> Some('c');  "aabb" -> None
// ---------------------------------------------------------------
pub fn first_unique_char(s: &str) -> Option<char> {
    todo!("đếm tần suất bằng HashMap rồi duyệt lại theo thứ tự")
}

// ---------------------------------------------------------------
// Bài 4 (chương 7): parse chuỗi "a,b,c" thành Vec<i32>.
//   Nếu có phần tử không phải số -> trả Err với phần tử hỏng đầu tiên.
// ---------------------------------------------------------------
pub fn parse_list(s: &str) -> Result<Vec<i32>, String> {
    todo!("split(',') + trim + parse, dùng ? hoặc collect::<Result<_,_>>()")
}

// ---------------------------------------------------------------
// Bài 5 (chương 9): tổng bình phương các số chẵn trong slice.
//   [1,2,3,4] -> 4 + 16 = 20
// ---------------------------------------------------------------
pub fn sum_even_squares(values: &[i64]) -> i64 {
    todo!("iter + filter + map + sum")
}

// ---------------------------------------------------------------
// Bài 6 (chương 5+9): gộp các khoảng chồng lấn.
//   [(1,3),(2,6),(8,10)] -> [(1,6),(8,10)]
// ---------------------------------------------------------------
pub fn merge_intervals(intervals: Vec<(i32, i32)>) -> Vec<(i32, i32)> {
    todo!("sort theo đầu khoảng rồi duyệt gộp dần")
}

// ---------------------------------------------------------------
// Bài 7 (chương 8): trait cho hình học. Cài `Perimeter` cho hai struct dưới.
// ---------------------------------------------------------------
pub trait Perimeter {
    fn perimeter(&self) -> f64;
}

pub struct Circle {
    pub radius: f64,
}

pub struct Triangle {
    pub a: f64,
    pub b: f64,
    pub c: f64,
}

// TODO: impl Perimeter for Circle    (2 * PI * radius)
// TODO: impl Perimeter for Triangle  (a + b + c)

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "bài 1 chưa làm"]
    fn exercise_1() {
        assert_eq!(count_primes(1), 0);
        assert_eq!(count_primes(10), 4); // 2,3,5,7
        assert_eq!(count_primes(30), 10);
    }

    #[test]
    #[ignore = "bài 2 chưa làm"]
    fn exercise_2() {
        assert_eq!(reverse_words("hoc rust moi ngay"), "ngay moi rust hoc");
        assert_eq!(reverse_words("mot"), "mot");
        assert_eq!(reverse_words(""), "");
    }

    #[test]
    #[ignore = "bài 3 chưa làm"]
    fn exercise_3() {
        assert_eq!(first_unique_char("aabbc"), Some('c'));
        assert_eq!(first_unique_char("swiss"), Some('w'));
        assert_eq!(first_unique_char("aabb"), None);
        assert_eq!(first_unique_char(""), None);
    }

    #[test]
    #[ignore = "bài 4 chưa làm"]
    fn exercise_4() {
        assert_eq!(parse_list("1, 2,3"), Ok(vec![1, 2, 3]));
        assert!(parse_list("1,x,3").is_err());
    }

    #[test]
    #[ignore = "bài 5 chưa làm"]
    fn exercise_5() {
        assert_eq!(sum_even_squares(&[1, 2, 3, 4]), 20);
        assert_eq!(sum_even_squares(&[1, 3]), 0);
        assert_eq!(sum_even_squares(&[]), 0);
    }

    #[test]
    #[ignore = "bài 6 chưa làm"]
    fn exercise_6() {
        assert_eq!(
            merge_intervals(vec![(1, 3), (2, 6), (8, 10)]),
            vec![(1, 6), (8, 10)]
        );
        assert_eq!(merge_intervals(vec![(5, 6), (1, 2)]), vec![(1, 2), (5, 6)]);
        assert_eq!(merge_intervals(vec![]), vec![]);
    }

    #[test]
    #[ignore = "bài 7 chưa làm"]
    fn exercise_7() {
        // Bỏ comment sau khi đã impl:
        // assert!((Circle { radius: 1.0 }.perimeter() - 6.283185).abs() < 1e-5);
        // assert_eq!(Triangle { a: 3.0, b: 4.0, c: 5.0 }.perimeter(), 12.0);
    }
}
