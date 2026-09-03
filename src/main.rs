//! Rust Playground — chương trình học Rust theo từng chương.
//!
//! Chạy:
//!   cargo run                 -> hiện danh sách chương
//!   cargo run -- 3            -> chạy chương 3
//!   cargo run -- all          -> chạy tất cả
//!   cargo test                -> chạy bài tập (phần TODO trong src/exercises.rs)

mod chapters;
mod exercises;

/// Mỗi chương gồm: số thứ tự, tiêu đề, và hàm demo.
struct Chapter {
    id: u32,
    title: &'static str,
    run: fn(),
}

const CHAPTERS: &[Chapter] = &[
    Chapter {
        id: 1,
        title: "Biến, kiểu dữ liệu, hàm",
        run: chapters::c01_basics::run,
    },
    Chapter {
        id: 2,
        title: "Điều khiển luồng (if/loop/match)",
        run: chapters::c02_control_flow::run,
    },
    Chapter {
        id: 3,
        title: "Ownership — trái tim của Rust",
        run: chapters::c03_ownership::run,
    },
    Chapter {
        id: 4,
        title: "Borrowing & lifetimes",
        run: chapters::c04_borrowing::run,
    },
    Chapter {
        id: 5,
        title: "Struct, enum, pattern matching",
        run: chapters::c05_structs_enums::run,
    },
    Chapter {
        id: 6,
        title: "Collections: Vec, String, HashMap",
        run: chapters::c06_collections::run,
    },
    Chapter {
        id: 7,
        title: "Xử lý lỗi: Option, Result, ?",
        run: chapters::c07_errors::run,
    },
    Chapter {
        id: 8,
        title: "Generics & traits",
        run: chapters::c08_traits::run,
    },
    Chapter {
        id: 9,
        title: "Closure & iterator",
        run: chapters::c09_iterators::run,
    },
    Chapter {
        id: 10,
        title: "Smart pointer: Box, Rc, RefCell",
        run: chapters::c10_smart_pointers::run,
    },
    Chapter {
        id: 11,
        title: "Đa luồng: thread, channel, Mutex",
        run: chapters::c11_concurrency::run,
    },
    Chapter {
        id: 12,
        title: "Module, test, và dự án nhỏ",
        run: chapters::c12_project::run,
    },
];

fn main() {
    let arg = std::env::args().nth(1);

    match arg.as_deref() {
        None => print_menu(),
        // `cargo run -- ex 3` hoặc `cargo run -- ex all` (viết "bai" cũng được)
        Some("ex") | Some("bai") => {
            let n = std::env::args().nth(2);
            match n.as_deref() {
                Some("all") | None => (1..=7).for_each(exercises::run_exercise),
                Some(s) => match s.parse::<u32>() {
                    Ok(i) => exercises::run_exercise(i),
                    Err(_) => eprintln!("Dùng: cargo run -- ex <1..7>"),
                },
            }
        }
        Some("all") => {
            for ch in CHAPTERS {
                run_chapter(ch);
            }
        }
        Some(a) => match a.parse::<u32>() {
            Ok(id) => match CHAPTERS.iter().find(|c| c.id == id) {
                Some(ch) => run_chapter(ch),
                None => {
                    eprintln!("Không có chương {id}.");
                    print_menu();
                }
            },
            Err(_) => {
                eprintln!("Tham số không hợp lệ: {a}");
                print_menu();
            }
        },
    }
}

fn print_menu() {
    println!("\n=== RUST PLAYGROUND — học Rust theo chương ===\n");
    for ch in CHAPTERS {
        println!("  {:>2}. {}", ch.id, ch.title);
    }
    println!("\nChạy chương : cargo run -- <số chương>   |   cargo run -- all");
    println!("Chạy bài tập: cargo run -- ex <1..7>      |   cargo run -- ex all");
    println!("Kiểm tra    : cargo test   (làm TODO trong src/exercises.rs trước)\n");
}

fn run_chapter(ch: &Chapter) {
    println!("\n{}", "=".repeat(60));
    println!("CHƯƠNG {} — {}", ch.id, ch.title);
    println!("{}", "=".repeat(60));
    (ch.run)();
}
