//! Chương 6 — Vec, String, HashMap, HashSet, BTreeMap.

use std::collections::{BTreeMap, HashMap, HashSet};

pub fn run() {
    // ---------- Vec ----------
    let mut v: Vec<i32> = Vec::new();
    v.push(3);
    v.push(1);
    v.extend([4, 1, 5]);
    println!("Vec = {:?}", v);

    // Truy cập: index panic nếu vượt biên, `get` trả Option -> an toàn hơn.
    println!("v[0] = {}, v.get(99) = {:?}", v[0], v.get(99));

    v.sort();
    v.dedup(); // xoá phần tử trùng LIỀN KỀ (nên sort trước)
    println!("sau sort + dedup = {:?}", v);

    v.retain(|&x| x != 4); // giữ lại phần tử thoả điều kiện
    println!("sau retain (bỏ 4) = {:?}", v);

    // ---------- String vs &str ----------
    // String: sở hữu, trên heap, co giãn được. &str: slice mượn, chỉ đọc.
    let mut s = String::from("Xin");
    s.push(' ');
    s.push_str("chào");
    let full = s.clone() + " Rust"; // `+` nhận String bên trái, &str bên phải
    println!(
        "String = {full:?}, len(byte) = {}, số ký tự = {}",
        full.len(),
        full.chars().count()
    );

    // Chuỗi UTF-8: KHÔNG index bằng số được, phải duyệt char hoặc dùng slice byte hợp lệ.
    print!("từng ký tự: ");
    for c in "chào".chars() {
        print!("[{c}] ");
    }
    println!();

    println!("in hoa = {}", full.to_uppercase());
    println!(
        "tách theo khoảng trắng = {:?}",
        full.split_whitespace().collect::<Vec<_>>()
    );

    // ---------- HashMap ----------
    let mut scores: HashMap<String, u32> = HashMap::new();
    scores.insert("An".to_string(), 8);
    scores.insert("Bình".to_string(), 9);

    // entry API: chèn nếu chưa có, rồi sửa tại chỗ.
    *scores.entry("An".to_string()).or_insert(0) += 2;
    scores.entry("Chi".to_string()).or_insert(7);

    let mut pairs: Vec<_> = scores.iter().collect();
    pairs.sort(); // HashMap không có thứ tự -> sort để in ổn định
    println!("HashMap = {:?}", pairs);
    println!(
        "điểm của An = {:?}, của X = {:?}",
        scores.get("An"),
        scores.get("X")
    );

    // Ứng dụng kinh điển: đếm tần suất từ.
    let text = "rust an toan rust nhanh rust vui";
    let counts = word_count(text);
    let mut sorted: Vec<_> = counts.into_iter().collect();
    sorted.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    println!("tần suất từ = {:?}", sorted);

    // ---------- HashSet ----------
    let a: HashSet<i32> = [1, 2, 3, 4].into_iter().collect();
    let b: HashSet<i32> = [3, 4, 5].into_iter().collect();
    let mut common: Vec<_> = a.intersection(&b).copied().collect();
    common.sort();
    println!("giao của hai tập = {:?}", common);

    // ---------- BTreeMap: luôn sắp theo khoá ----------
    let mut bt = BTreeMap::new();
    bt.insert("z", 26);
    bt.insert("a", 1);
    bt.insert("m", 13);
    println!("BTreeMap (tự sắp xếp) = {:?}", bt);
}

/// Đếm số lần xuất hiện của mỗi từ.
fn word_count(text: &str) -> HashMap<&str, usize> {
    let mut counts = HashMap::new();
    for word in text.split_whitespace() {
        *counts.entry(word).or_insert(0) += 1;
    }
    counts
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
    fn test_word_count() {
        let m = word_count("a b a c a");
        assert_eq!(m["a"], 3);
        assert_eq!(m["b"], 1);
        assert_eq!(m.get("z"), None);
    }

    #[test]
    fn test_word_count_empty() {
        assert!(word_count("").is_empty());
    }
}
