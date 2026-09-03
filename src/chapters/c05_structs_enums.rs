//! Chương 5 — Struct, enum và pattern matching.

pub fn run() {
    // 1. Struct thường + impl block.
    let mut rect = Rectangle {
        width: 30,
        height: 50,
    };
    println!("{:?}", rect);
    println!("diện tích = {}", rect.area());
    rect.scale(2);
    println!(
        "sau khi phóng to 2 lần: {:?}, diện tích = {}",
        rect,
        rect.area()
    );

    let sq = Rectangle::square(25); // hàm liên kết (associated function)
    println!(
        "hình vuông: {:?}, rect chứa được sq? {}",
        sq,
        rect.can_hold(&sq)
    );

    // 2. Tuple struct và unit struct.
    let color = Color(255, 128, 0);
    println!("màu RGB = ({}, {}, {})", color.0, color.1, color.2);

    // 3. Enum với dữ liệu kèm theo — mạnh hơn enum của C/Java rất nhiều.
    let commands = vec![
        Command::Quit,
        Command::Move { x: 10, y: -3 },
        Command::Write(String::from("hello")),
        Command::ChangeColor(0, 128, 255),
    ];
    for cmd in &commands {
        println!("{}", process(cmd));
    }

    // 4. Pattern matching nâng cao.
    let maybe = Some(5);
    // if let: chỉ quan tâm một nhánh.
    if let Some(n) = maybe {
        println!("if let: có giá trị {n}");
    }
    // let else: lấy giá trị hoặc thoát sớm.
    let Some(n) = maybe else {
        return;
    };
    println!("let else: n = {n}");

    // Binding với `@` và nhiều pattern với `|`.
    for i in [1, 3, 5, 9] {
        let desc = match i {
            x @ 1..=3 => format!("nhỏ ({x})"),
            5 | 7 => String::from("năm hoặc bảy"),
            _ => String::from("khác"),
        };
        println!("{i} -> {desc}");
    }

    // Destructuring struct trong match.
    let point = Point { x: 0, y: 7 };
    match point {
        Point { x: 0, y: 0 } => println!("gốc tọa độ"),
        Point { x: 0, y } => println!("trên trục tung, y = {y}"),
        Point { x, y: 0 } => println!("trên trục hoành, x = {x}"),
        Point { x, y } => println!("({x}, {y})"),
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Rectangle {
    width: u32,
    height: u32,
}

impl Rectangle {
    /// Hàm liên kết (không có `self`) — dùng như constructor.
    fn square(side: u32) -> Self {
        Self {
            width: side,
            height: side,
        }
    }

    /// `&self` = mượn để đọc.
    fn area(&self) -> u32 {
        self.width * self.height
    }

    /// `&mut self` = mượn để sửa.
    fn scale(&mut self, factor: u32) {
        self.width *= factor;
        self.height *= factor;
    }

    fn can_hold(&self, other: &Rectangle) -> bool {
        self.width >= other.width && self.height >= other.height
    }
}

struct Color(u8, u8, u8);

#[derive(Debug)]
struct Point {
    x: i32,
    y: i32,
}

/// Enum mỗi biến thể mang kiểu dữ liệu riêng.
#[derive(Debug)]
enum Command {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(u8, u8, u8),
}

fn process(cmd: &Command) -> String {
    match cmd {
        Command::Quit => String::from("thoát chương trình"),
        Command::Move { x, y } => format!("di chuyển tới ({x}, {y})"),
        Command::Write(s) => format!("viết ra: {s}"),
        Command::ChangeColor(r, g, b) => format!("đổi màu sang #{r:02X}{g:02X}{b:02X}"),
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
    fn test_area() {
        assert_eq!(
            Rectangle {
                width: 3,
                height: 4
            }
            .area(),
            12
        );
        assert_eq!(Rectangle::square(5).area(), 25);
    }

    #[test]
    fn test_can_hold() {
        let big = Rectangle {
            width: 10,
            height: 10,
        };
        assert!(big.can_hold(&Rectangle::square(5)));
        assert!(!big.can_hold(&Rectangle {
            width: 20,
            height: 1
        }));
    }

    #[test]
    fn test_process() {
        assert_eq!(process(&Command::Quit), "thoát chương trình");
        assert_eq!(
            process(&Command::Move { x: 1, y: 2 }),
            "di chuyển tới (1, 2)"
        );
        assert_eq!(
            process(&Command::ChangeColor(0, 128, 255)),
            "đổi màu sang #0080FF"
        );
    }
}
