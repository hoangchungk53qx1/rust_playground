//! Chương 8 — Generics và traits (giống interface, nhưng mạnh hơn).

use std::fmt::{self, Display};

pub fn run() {
    // 1. Hàm generic — một hàm dùng cho nhiều kiểu.
    println!("largest của số   = {:?}", largest(&[3, 7, 2, 9, 4]));
    println!("largest của chữ  = {:?}", largest(&['a', 'z', 'm']));
    println!("largest mảng rỗng = {:?}", largest::<i32>(&[]));

    // 2. Trait: định nghĩa hành vi chung.
    let article = Article {
        title: "Rust 2024".to_string(),
        author: "An".to_string(),
    };
    let tweet = Tweet {
        username: "binh".to_string(),
        content: "Học Rust ngày thứ 8!".to_string(),
    };

    notify(&article);
    notify(&tweet);

    // 3. Trait object — nhiều kiểu khác nhau trong cùng một Vec (dynamic dispatch).
    let feed: Vec<Box<dyn Summary>> = vec![Box::new(article), Box::new(tweet)];
    for item in &feed {
        println!("  * {}", item.summarize());
    }

    // 4. Default method — trait cung cấp sẵn cài đặt mặc định.
    println!(
        "{}",
        Tweet {
            username: "chi".into(),
            content: "hi".into()
        }
        .short_title()
    );

    // 5. Cài trait chuẩn: Display, PartialOrd, Default...
    let a = Money {
        amount: 1500,
        currency: "VND",
    };
    let b = Money {
        amount: 990,
        currency: "VND",
    };
    println!(
        "Display: {a} và {b}; lớn hơn là {}",
        if a > b { &a } else { &b }
    );
    println!("Default: {:?}", Money::default());

    // 6. `impl Trait` ở vị trí tham số và ở giá trị trả về.
    println!("describe: {}", describe(42));
    let it = make_iterator(3);
    println!("iterator trả về từ hàm: {:?}", it.collect::<Vec<_>>());
}

/// `T: PartialOrd + Copy` là trait bound — T phải so sánh được và copy được.
fn largest<T: PartialOrd + Copy>(list: &[T]) -> Option<T> {
    let mut it = list.iter();
    let mut max = *it.next()?;
    for &x in it {
        if x > max {
            max = x;
        }
    }
    Some(max)
}

/// Trait = tập hành vi. `summarize` bắt buộc, `short_title` có sẵn mặc định.
trait Summary {
    fn summarize(&self) -> String;

    fn short_title(&self) -> String {
        format!("(mặc định) {}", self.summarize())
    }
}

struct Article {
    title: String,
    author: String,
}

struct Tweet {
    username: String,
    content: String,
}

impl Summary for Article {
    fn summarize(&self) -> String {
        format!("{} — bởi {}", self.title, self.author)
    }

    fn short_title(&self) -> String {
        self.title.clone()
    }
}

impl Summary for Tweet {
    fn summarize(&self) -> String {
        format!("@{}: {}", self.username, self.content)
    }
}

/// `impl Summary` ở tham số = generic ngắn gọn (static dispatch).
fn notify(item: &impl Summary) {
    println!("Tin mới! {}", item.summarize());
}

/// Struct tự cài Display + so sánh + Default.
#[derive(Debug, PartialEq, PartialOrd)]
struct Money {
    amount: i64,
    currency: &'static str,
}

impl Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", self.amount, self.currency)
    }
}

impl Default for Money {
    fn default() -> Self {
        Money {
            amount: 0,
            currency: "VND",
        }
    }
}

fn describe(x: impl Display) -> String {
    format!("giá trị = {x}")
}

/// `impl Iterator` = trả về một iterator mà không cần nêu kiểu cụ thể.
fn make_iterator(n: u32) -> impl Iterator<Item = u32> {
    (0..n).map(|x| x * x)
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
    fn test_largest() {
        assert_eq!(largest(&[1, 5, 3]), Some(5));
        assert_eq!(largest::<i32>(&[]), None);
        assert_eq!(largest(&[2.5, 1.0]), Some(2.5));
    }

    #[test]
    fn test_summarize() {
        let t = Tweet {
            username: "a".into(),
            content: "b".into(),
        };
        assert_eq!(t.summarize(), "@a: b");
        assert_eq!(t.short_title(), "(mặc định) @a: b");
    }

    #[test]
    fn test_money() {
        assert_eq!(Money::default().to_string(), "0 VND");
        assert!(
            Money {
                amount: 10,
                currency: "VND"
            } > Money {
                amount: 5,
                currency: "VND"
            }
        );
    }
}
