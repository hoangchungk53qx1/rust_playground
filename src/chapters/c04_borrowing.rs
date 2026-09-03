//! Chương 4 — Borrowing (&, &mut) và lifetimes.
//!
//! Quy tắc mượn: tại một thời điểm, với cùng một dữ liệu, bạn có thể có
//!   - NHIỀU tham chiếu bất biến `&T`, HOẶC
//!   - ĐÚNG MỘT tham chiếu khả biến `&mut T`
//!
//! nhưng không đồng thời cả hai. Đây là thứ chặn data race ngay lúc biên dịch.

pub fn run() {
    // 1. Mượn bất biến: đọc được, không sửa được, mượn bao nhiêu lần cũng OK.
    let s = String::from("Rust rất vui");
    let r1 = &s;
    let r2 = &s;
    println!(
        "hai tham chiếu cùng lúc: {r1} / {r2}, độ dài = {}",
        length(&s)
    );

    // 2. Mượn khả biến: sửa được, nhưng độc quyền.
    let mut greeting = String::from("Xin chào");
    append(&mut greeting, ", thế giới!");
    println!("sau khi sửa qua &mut: {greeting}");

    // 3. NLL: phạm vi mượn kết thúc ở lần dùng cuối, không phải cuối scope.
    let mut numbers = vec![1, 2, 3];
    let first = &numbers[0];
    println!("phần tử đầu = {first}"); // lần dùng cuối của `first` -> mượn hết hiệu lực
    numbers.push(4); // giờ mượn khả biến mới hợp lệ
    println!("numbers = {:?}", numbers);

    // 4. Slice — mượn một phần dữ liệu, không copy.
    let sentence = String::from("hoc rust moi ngay");
    println!("từ đầu tiên = {:?}", first_word(&sentence));
    let values = [10, 20, 30, 40, 50];
    println!(
        "slice giữa = {:?}, tổng = {}",
        &values[1..4],
        values[1..4].iter().sum::<i32>()
    );

    // 5. Lifetime: nói cho compiler biết kết quả sống cùng đầu vào nào.
    let a = String::from("chuoi dai hon");
    {
        let b = String::from("ngan");
        let result = longer(&a, &b);
        println!("chuỗi dài hơn = {result}"); // phải dùng khi b còn sống
    }

    // 6. Struct chứa tham chiếu -> bắt buộc khai báo lifetime.
    let text = String::from("Câu một. Câu hai.");
    let quote = Quote {
        content: text.split('.').next().expect("có ít nhất 1 câu"),
    };
    println!("trích dẫn: {:?} (nội dung: {})", quote, quote.content);
}

fn length(s: &str) -> usize {
    s.len()
} // s chỉ là tham chiếu -> không drop dữ liệu gốc

fn append(s: &mut String, suffix: &str) {
    s.push_str(suffix);
}

/// Trả về slice của từ đầu tiên; `&str` mượn trực tiếp từ `s`.
fn first_word(s: &str) -> &str {
    match s.as_bytes().iter().position(|&b| b == b' ') {
        Some(i) => &s[..i],
        None => s,
    }
}

/// `'a` nghĩa là: giá trị trả về sống ít nhất bằng tham số ngắn hạn hơn.
fn longer<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() >= y.len() { x } else { y }
}

/// Struct giữ tham chiếu phải gắn lifetime để không "trỏ vào rác".
#[derive(Debug)]
struct Quote<'a> {
    content: &'a str,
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
    fn test_first_word() {
        assert_eq!(first_word("hoc rust"), "hoc");
        assert_eq!(first_word("mot"), "mot");
        assert_eq!(first_word(""), "");
    }

    #[test]
    fn test_longer() {
        assert_eq!(longer("abcd", "xy"), "abcd");
        assert_eq!(longer("ab", "xyz"), "xyz");
    }

    #[test]
    fn test_append() {
        let mut s = String::from("a");
        append(&mut s, "bc");
        assert_eq!(s, "abc");
    }
}
