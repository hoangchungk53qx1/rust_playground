# Rust Playground — học Rust từ đầu

12 chương, mỗi chương là một file chạy được, có chú thích tiếng Việt và test đi kèm.

## Chạy

```bash
cargo run              # xem danh sách chương
cargo run -- 3         # chạy chương 3 (Ownership)
cargo run -- all       # chạy hết 12 chương

cargo run -- ex 1      # chạy thử bài tập 1, in kết quả từng ca
cargo run -- ex all    # chạy thử cả 7 bài

cargo test             # chạy toàn bộ test
cargo test c03         # chỉ test của chương 3
cargo test exercise_1  # chỉ test của bài tập 1
cargo clippy           # linter, gợi ý viết Rust "đúng chất"
```

### Chạy thẳng một file, không qua cargo

Mỗi file chương có sẵn `fn main()` nên biên dịch riêng được:

```bash
rustc --edition 2024 src/chapters/c01_basics.rs -o /tmp/c01 && /tmp/c01

# hoặc dùng script cho gọn:
./chay.sh 1                                # theo số chương
./chay.sh src/chapters/c05_structs_enums.rs
```

Bắt buộc có `--edition 2024`: `rustc` trần mặc định dùng edition 2015, cú pháp
khác khá nhiều (ví dụ `[1,2,3].into_iter()` ở 2015 trả ra tham chiếu chứ không
phải giá trị). `cargo` tự đọc edition từ `Cargo.toml` nên không gặp vấn đề này.

## Nội dung

| # | Chương | File |
|---|--------|------|
| 1 | Biến, kiểu dữ liệu, hàm | `src/chapters/c01_basics.rs` |
| 2 | if / loop / while / for / match | `src/chapters/c02_control_flow.rs` |
| 3 | **Ownership** — move, clone, drop | `src/chapters/c03_ownership.rs` |
| 4 | **Borrowing** — `&`, `&mut`, slice, lifetime | `src/chapters/c04_borrowing.rs` |
| 5 | struct, enum, pattern matching | `src/chapters/c05_structs_enums.rs` |
| 6 | Vec, String, HashMap, HashSet, BTreeMap | `src/chapters/c06_collections.rs` |
| 7 | Option, Result, toán tử `?`, lỗi tự định nghĩa | `src/chapters/c07_errors.rs` |
| 8 | Generics, trait, trait object | `src/chapters/c08_traits.rs` |
| 9 | Closure và iterator | `src/chapters/c09_iterators.rs` |
| 10 | Box, Rc, RefCell, cây nhị phân | `src/chapters/c10_smart_pointers.rs` |
| 11 | thread, channel, Mutex, Arc, atomic | `src/chapters/c11_concurrency.rs` |
| 12 | Dự án nhỏ: quản lý công việc | `src/chapters/c12_project.rs` |

## Bài tập

`src/exercises.rs` có 7 bài với test viết sẵn (đang `#[ignore]`).

1. Mở file, làm phần `todo!()`.
2. Chạy `cargo run -- ex 1` để xem ngay kết quả từng ca:
   - `…` = chưa làm (còn `todo!()`)
   - `✗` = sai, có in ra giá trị thật và giá trị mong đợi
   - `✓` = đúng
3. Làm xong thì xoá dòng `#[ignore]` của bài đó và chạy `cargo test exercise_1`.

## Lộ trình gợi ý

- **Ngày 1-2**: chương 1, 2 + bài tập 1, 2.
- **Ngày 3-4**: chương 3, 4 — phần khó nhất, đọc kỹ và thử cố tình sửa code cho lỗi để xem compiler nói gì. Compiler Rust là người thầy tốt nhất.
- **Ngày 5-6**: chương 5, 6, 7 + bài tập 3, 4.
- **Ngày 7-8**: chương 8, 9 + bài tập 5, 6, 7.
- **Ngày 9-10**: chương 10, 11, 12 — rồi tự mở rộng dự án chương 12 (lưu ra file, thêm hạn chót, đọc lệnh từ stdin).

## Mẹo học

- Cố tình phá code cho lỗi biên dịch rồi đọc thông báo — Rust giải thích rất chi tiết.
- `cargo clippy` chỉ ra cách viết idiomatic hơn.
- `cargo fmt` để format tự động.
- Sách chính thức: <https://doc.rust-lang.org/book/> — bản tiếng Việt: <https://rust-lang-vietnam.github.io/>

## Lộ trình 14 ngày (web)

`docs/index.html` là trang học 14 ngày: mỗi ngày một chương hoặc cụm bài tập,
gồm phần lý thuyết với câu hỏi nhỏ sau từng điểm, đoạn code trích từ chương,
câu hỏi tổng hợp có gợi ý và đáp án. Tiến độ lưu trong trình duyệt.

Mở trực tiếp file bằng trình duyệt, hoặc bật GitHub Pages
(Settings → Pages → Deploy from a branch → `master`, thư mục `/docs`).
