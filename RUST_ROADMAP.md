# Lộ trình học Rust (Rust Learning Roadmap)

## Giới thiệu
Rust là một ngôn ngữ lập trình hệ thống hiện đại, tập trung vào tính an toàn, tốc độ và tính đồng thời. Lộ trình này sẽ hướng dẫn bạn từng bước từ cơ bản đến nâng cao.

---

## 🎯 Giai đoạn 1: Khởi đầu (Beginner - 2-4 tuần)

### 1.1 Cài đặt và Thiết lập môi trường
- [ ] Cài đặt Rust qua [rustup](https://rustup.rs/)
- [ ] Cài đặt IDE/Editor (VS Code + rust-analyzer, IntelliJ IDEA, hoặc Vim/Neovim)
- [ ] Tìm hiểu về Cargo (package manager của Rust)
- [ ] Tạo project đầu tiên với `cargo new`

### 1.2 Các khái niệm cơ bản
- [ ] Hello World và cấu trúc chương trình Rust
- [ ] Variables và Mutability (`let`, `let mut`)
- [ ] Data types cơ bản (integers, floats, booleans, characters)
- [ ] Functions và return values
- [ ] Comments và documentation
- [ ] Control flow (if/else, loop, while, for)

### 1.3 Ownership - Khái niệm quan trọng nhất
- [ ] Ownership rules
- [ ] Move semantics
- [ ] Clone và Copy traits
- [ ] References và Borrowing (`&` và `&mut`)
- [ ] Slice type

### 1.4 Compound Types
- [ ] Tuples
- [ ] Arrays
- [ ] Vectors (`Vec<T>`)
- [ ] Strings (`String` vs `&str`)
- [ ] Hash Maps

**Dự án thực hành:**
- Calculator đơn giản
- Todo list console app
- Number guessing game

---

## 🚀 Giai đoạn 2: Trung cấp (Intermediate - 4-6 tuần)

### 2.1 Structs và Methods
- [ ] Định nghĩa và sử dụng Structs
- [ ] Methods và Associated functions
- [ ] Tuple structs và Unit structs
- [ ] Struct update syntax

### 2.2 Enums và Pattern Matching
- [ ] Định nghĩa Enums
- [ ] Option<T> enum
- [ ] Result<T, E> enum
- [ ] Pattern matching với `match`
- [ ] `if let` và `while let`

### 2.3 Error Handling
- [ ] `panic!` macro
- [ ] `Result<T, E>` để xử lý lỗi recoverable
- [ ] `?` operator
- [ ] Custom error types
- [ ] Best practices cho error handling

### 2.4 Modules và Packages
- [ ] Modules system (`mod`, `pub`)
- [ ] File organization
- [ ] `use` keyword
- [ ] Crates và external dependencies
- [ ] Workspaces

### 2.5 Collections nâng cao
- [ ] `HashMap<K, V>`
- [ ] `HashSet<T>`
- [ ] `BTreeMap` và `BTreeSet`
- [ ] `VecDeque`

### 2.6 Generic Types
- [ ] Generic functions
- [ ] Generic structs
- [ ] Generic enums
- [ ] Trait bounds

### 2.7 Traits
- [ ] Định nghĩa traits
- [ ] Implementing traits
- [ ] Default implementations
- [ ] Trait bounds
- [ ] Trait objects (`dyn`)
- [ ] Common traits (Debug, Clone, Copy, PartialEq)

**Dự án thực hành:**
- File parser (CSV, JSON)
- CLI application với structopt hoặc clap
- Simple REST API client
- Library crate có thể tái sử dụng

---

## 💪 Giai đoạn 3: Nâng cao (Advanced - 6-8 tuần)

### 3.1 Lifetimes
- [ ] Lifetime annotations
- [ ] Lifetime elision rules
- [ ] Static lifetime
- [ ] Lifetime bounds on generic types
- [ ] Higher-Ranked Trait Bounds (HRTB)

### 3.2 Smart Pointers
- [ ] `Box<T>` - heap allocation
- [ ] `Rc<T>` - reference counting
- [ ] `Arc<T>` - atomic reference counting
- [ ] `RefCell<T>` - interior mutability
- [ ] `Mutex<T>` và `RwLock<T>`
- [ ] `Cow<T>` - Clone on Write

### 3.3 Iterators và Closures
- [ ] Closures syntax
- [ ] Closures và ownership
- [ ] Iterator trait
- [ ] Iterator adaptors (map, filter, fold)
- [ ] Creating custom iterators
- [ ] Zero-cost abstractions

### 3.4 Concurrency
- [ ] Threads với `std::thread`
- [ ] Message passing với channels
- [ ] Shared state với `Mutex` và `Arc`
- [ ] `Send` và `Sync` traits
- [ ] Thread safety guarantees

### 3.5 Async Programming
- [ ] `async`/`await` syntax
- [ ] Futures
- [ ] Async runtimes (Tokio, async-std)
- [ ] Async traits
- [ ] Streams

### 3.6 Macros
- [ ] Declarative macros với `macro_rules!`
- [ ] Procedural macros
- [ ] Derive macros
- [ ] Attribute macros
- [ ] Function-like macros

### 3.7 Unsafe Rust
- [ ] `unsafe` keyword
- [ ] Raw pointers
- [ ] Unsafe functions
- [ ] FFI (Foreign Function Interface)
- [ ] Khi nào cần dùng unsafe

### 3.8 Advanced Types
- [ ] Newtype pattern
- [ ] Type aliases
- [ ] Never type (`!`)
- [ ] Dynamically sized types
- [ ] Function pointers

**Dự án thực hành:**
- Multi-threaded web server
- Async chat application
- Command-line tool with async I/O
- Database ORM hoặc query builder
- Custom procedural macro

---

## 🎓 Giai đoạn 4: Chuyên sâu (Expert - Tùy theo hướng đi)

### 4.1 Web Development
- [ ] **Frameworks:** Actix-web, Rocket, Axum, Warp
- [ ] **ORM:** Diesel, SeaORM, SQLx
- [ ] **Serialization:** Serde
- [ ] **WebAssembly:** wasm-bindgen, Yew, Leptos

### 4.2 Systems Programming
- [ ] Operating system concepts
- [ ] Memory management chi tiết
- [ ] Performance optimization
- [ ] Embedded Rust
- [ ] Kernel development

### 4.3 CLI Tools
- [ ] clap, structopt cho argument parsing
- [ ] colored output
- [ ] Progress bars
- [ ] Configuration management

### 4.4 Game Development
- [ ] Bevy engine
- [ ] Graphics programming
- [ ] Audio processing
- [ ] Game logic patterns

### 4.5 Data Science & ML
- [ ] ndarray
- [ ] Polars (dataframes)
- [ ] Linfa (machine learning)
- [ ] Integration với Python

### 4.6 Networking
- [ ] TCP/UDP sockets
- [ ] HTTP clients/servers
- [ ] WebSocket
- [ ] gRPC với tonic

---

## 📚 Tài nguyên học tập

### Sách và Documentation
- **The Rust Programming Language** (The Book) - [doc.rust-lang.org/book](https://doc.rust-lang.org/book/)
- **Rust by Example** - [doc.rust-lang.org/rust-by-example](https://doc.rust-lang.org/rust-by-example/)
- **The Rustonomicon** - Advanced topics
- **Rust Cookbook** - Common programming tasks

### Online Courses
- **Exercism Rust Track** - Practice exercises
- **Rustlings** - Small exercises to learn Rust
- **LetsGetRusty** - YouTube channel
- **Jon Gjengset's YouTube** - Advanced Rust streams

### Community
- [r/rust](https://reddit.com/r/rust) - Reddit community
- [users.rust-lang.org](https://users.rust-lang.org) - Official forum
- Discord servers: Rust Programming Language
- Stack Overflow - Tag: [rust]

### Tools và Utilities
- **rustfmt** - Code formatter
- **clippy** - Linter
- **rust-analyzer** - Language server
- **cargo-watch** - Auto rebuild
- **cargo-edit** - Manage dependencies
- **cargo-expand** - Expand macros

---

## 🎯 Lời khuyên học tập

1. **Thực hành hàng ngày:** Viết code Rust mỗi ngày, dù chỉ 30 phút
2. **Đọc compiler errors cẩn thận:** Rust compiler rất hữu ích, học cách hiểu error messages
3. **Bắt đầu với ownership:** Đây là khái niệm khó nhất nhưng quan trọng nhất
4. **Làm projects thực tế:** Áp dụng kiến thức vào các dự án có ý nghĩa
5. **Đọc code của người khác:** Xem cách người khác viết Rust trên GitHub
6. **Tham gia cộng đồng:** Đặt câu hỏi, giúp đỡ người khác
7. **Đừng bỏ cuộc sớm:** Rust có learning curve cao, nhưng đáng giá

---

## 📊 Timeline đề xuất

- **Tháng 1-2:** Giai đoạn 1 (Beginner)
- **Tháng 3-4:** Giai đoạn 2 (Intermediate)
- **Tháng 5-6:** Giai đoạn 3 (Advanced)
- **Tháng 7+:** Giai đoạn 4 (Chuyên sâu theo hướng đi)

**Lưu ý:** Timeline này linh hoạt tùy vào thời gian học tập của bạn.

---

## ✅ Checklist tổng quan

### Tôi đã học xong khi:
- [ ] Hiểu rõ ownership, borrowing, và lifetimes
- [ ] Có thể viết code Rust idiomatic
- [ ] Xử lý errors một cách hiệu quả
- [ ] Tự tin làm việc với traits và generics
- [ ] Hiểu và sử dụng được async/await
- [ ] Đã hoàn thành ít nhất 3-5 projects thực tế
- [ ] Có thể đọc và hiểu code Rust của người khác
- [ ] Contribute được vào open source projects

---

**Chúc bạn học tập hiệu quả! 🦀**

*Happy Coding with Rust!*
