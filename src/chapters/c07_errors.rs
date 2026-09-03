//! Chương 7 — Xử lý lỗi: Option, Result, toán tử `?`, lỗi tự định nghĩa.
//!
//! Rust không có exception. Lỗi là GIÁ TRỊ:
//!   - `Option<T>`  : có hoặc không có giá trị.
//!   - `Result<T,E>`: thành công `Ok(T)` hoặc thất bại `Err(E)`.

use std::fmt;

pub fn run() {
    // 1. Option — thay cho null.
    let v: Vec<i32> = vec![10, 20, 30];
    println!("phần tử thứ 1 = {:?}", v.get(1));
    println!("phần tử thứ 9 = {:?}", v.get(9));

    // Các cách bóc Option an toàn.
    println!("unwrap_or        -> {}", v.get(9).copied().unwrap_or(-1));
    println!(
        "unwrap_or_else (chỉ tính khi None) -> {}",
        v.get(9).copied().unwrap_or_else(|| v.iter().sum())
    );
    println!(
        "map + unwrap_or  -> {}",
        v.first().map(|x| x * 100).unwrap_or(0)
    );
    println!(
        "and_then (chuỗi) -> {:?}",
        v.first().copied().and_then(|x| x.checked_mul(1000))
    );

    // 2. Result — thao tác có thể thất bại.
    for s in ["42", "abc"] {
        match s.parse::<i32>() {
            Ok(n) => println!("parse {s:?} -> Ok({n})"),
            Err(e) => println!("parse {s:?} -> Err({e})"),
        }
    }

    // 3. Toán tử `?`: lỗi thì return sớm, không thì lấy giá trị ra.
    println!("divide(10, 2) = {:?}", divide(10.0, 2.0));
    println!("divide(10, 0) = {:?}", divide(10.0, 0.0));

    for input in ["8", "0", "xyz"] {
        match reciprocal(input) {
            Ok(x) => println!("nghịch đảo của {input:?} = {x}"),
            Err(e) => println!("lỗi với {input:?}: {e}"),
        }
    }

    // 4. Gom nhiều Result: collect thành Result<Vec<_>, _> — gặp lỗi đầu tiên là dừng.
    let good: Result<Vec<i32>, _> = ["1", "2", "3"].iter().map(|s| s.parse::<i32>()).collect();
    let bad: Result<Vec<i32>, _> = ["1", "x", "3"].iter().map(|s| s.parse::<i32>()).collect();
    println!("collect toàn số hợp lệ = {:?}", good);
    println!("collect có số hỏng     = {:?}", bad.is_err());

    // 5. Bỏ qua phần lỗi bằng filter_map.
    let valid: Vec<i32> = ["1", "x", "3"]
        .iter()
        .filter_map(|s| s.parse().ok())
        .collect();
    println!("lọc bỏ phần hỏng = {:?}", valid);
}

/// Lỗi tự định nghĩa: một enum liệt kê các cách thất bại.
#[derive(Debug, PartialEq)]
pub enum CalcError {
    DivideByZero,
    NotANumber(String),
}

/// Cài `Display` để in ra thông báo thân thiện cho người dùng.
impl fmt::Display for CalcError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CalcError::DivideByZero => write!(f, "không thể chia cho 0"),
            CalcError::NotANumber(s) => write!(f, "{s:?} không phải là số"),
        }
    }
}

/// Cài `Error` để dùng được với `Box<dyn Error>` và hệ sinh thái chuẩn.
impl std::error::Error for CalcError {}

pub fn divide(a: f64, b: f64) -> Result<f64, CalcError> {
    if b == 0.0 {
        Err(CalcError::DivideByZero)
    } else {
        Ok(a / b)
    }
}

/// `?` ở đây làm hai việc: thoát sớm khi parse lỗi, và khi chia lỗi.
pub fn reciprocal(s: &str) -> Result<f64, CalcError> {
    let n: f64 = s
        .parse()
        .map_err(|_| CalcError::NotANumber(s.to_string()))?;
    let result = divide(1.0, n)?;
    Ok(result)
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
    fn test_divide() {
        assert_eq!(divide(10.0, 2.0), Ok(5.0));
        assert_eq!(divide(1.0, 0.0), Err(CalcError::DivideByZero));
    }

    #[test]
    fn test_reciprocal() {
        assert_eq!(reciprocal("4"), Ok(0.25));
        assert_eq!(reciprocal("0"), Err(CalcError::DivideByZero));
        assert_eq!(
            reciprocal("abc"),
            Err(CalcError::NotANumber("abc".to_string()))
        );
    }

    #[test]
    fn test_error_message() {
        assert_eq!(CalcError::DivideByZero.to_string(), "không thể chia cho 0");
    }
}
