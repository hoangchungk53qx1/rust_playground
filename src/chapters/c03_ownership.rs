//! Chương 3 — Ownership: cơ chế quản lý bộ nhớ không cần GC.
//!
//! Ba quy tắc:
//!   1. Mỗi giá trị có đúng MỘT owner.
//!   2. Tại một thời điểm chỉ có một owner.
//!   3. Owner ra khỏi scope -> giá trị bị drop (giải phóng).

pub fn run() {
    // 1. Kiểu trên stack (Copy): gán = sao chép, cả hai biến vẫn dùng được.
    let a = 5;
    let b = a; // i32 implement Copy
    println!("Copy: a = {a}, b = {b} (cả hai còn sống)");

    // 2. Kiểu trên heap (String): gán = MOVE, biến cũ mất quyền sở hữu.
    let s1 = String::from("xin chào");
    let s2 = s1; // s1 bị move -> dùng s1 nữa sẽ lỗi biên dịch
    println!("Move: s2 = {s2} (s1 không còn dùng được)");

    // Muốn giữ cả hai thì clone (tốn kém: copy cả dữ liệu trên heap).
    let s3 = s2.clone();
    println!("Clone: s2 = {s2}, s3 = {s3}");

    // 3. Truyền vào hàm cũng là move.
    let s = String::from("dữ liệu");
    take_ownership(s); // s bị move vào hàm và drop ở cuối hàm đó
    // println!("{s}"); // <- bỏ comment sẽ KHÔNG biên dịch được

    // 4. Hàm có thể trả quyền sở hữu lại.
    let s = String::from("quả bóng");
    let s = take_and_give_back(s);
    println!("Nhận lại: {s}");

    // 5. Drop chạy tự động theo thứ tự ngược lúc khai báo.
    println!("-- minh hoạ Drop --");
    {
        let _x = Resource("A");
        let _y = Resource("B");
        println!("   sắp ra khỏi scope...");
    } // B drop trước, rồi tới A
    println!("-- hết scope --");

    // 6. Ownership khi làm việc với Vec.
    let words = vec![String::from("một"), String::from("hai")];
    let total = total_length(&words); // mượn, không move
    println!("words vẫn dùng được: {:?}, tổng độ dài = {total}", words);
}

fn take_ownership(s: String) {
    println!("Hàm nhận và sở hữu: {s}");
} // s bị drop tại đây

fn take_and_give_back(s: String) -> String {
    println!("Hàm mượn tạm rồi trả: {s}");
    s // trả quyền sở hữu ra ngoài
}

/// `&[String]` = mượn, không lấy quyền sở hữu (xem chương 4).
fn total_length(words: &[String]) -> usize {
    words.iter().map(|s| s.len()).sum()
}

/// Struct in ra thông báo khi bị hủy — để thấy Drop chạy lúc nào.
struct Resource(&'static str);

impl Drop for Resource {
    fn drop(&mut self) {
        println!("   drop tài nguyên {}", self.0);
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
    fn test_total_length() {
        let words = vec![String::from("ab"), String::from("cde")];
        assert_eq!(total_length(&words), 5);
        // words vẫn dùng được vì hàm chỉ mượn.
        assert_eq!(words.len(), 2);
    }

    #[test]
    fn test_give_back_ownership() {
        let s = String::from("x");
        let s = take_and_give_back(s);
        assert_eq!(s, "x");
    }
}
