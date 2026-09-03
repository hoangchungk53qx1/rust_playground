//! Chương 10 — Smart pointer: Box, Rc, RefCell.

use std::cell::RefCell;
use std::rc::Rc;

pub fn run() {
    // 1. Box<T>: đưa dữ liệu lên heap. Cần khi kiểu có kích thước không xác định
    //    lúc biên dịch — ví dụ struct đệ quy.
    let list = List::Cons(
        1,
        Box::new(List::Cons(2, Box::new(List::Cons(3, Box::new(List::Nil))))),
    );
    println!("danh sách liên kết = {:?}", list);
    println!("tổng các phần tử   = {}", sum_list(&list));

    // 2. Cây nhị phân tìm kiếm dùng Box.
    let mut tree = Tree::Empty;
    for x in [5, 3, 8, 1, 4, 7, 9] {
        tree.insert(x);
    }
    println!("duyệt cây theo thứ tự tăng dần = {:?}", tree.in_order());
    println!(
        "cây có chứa 7? {} — chứa 6? {}",
        tree.contains(7),
        tree.contains(6)
    );

    // 3. Rc<T>: nhiều chủ sở hữu cùng đọc một dữ liệu (chỉ đơn luồng).
    let shared = Rc::new(String::from("dữ liệu dùng chung"));
    println!("số chủ sở hữu ban đầu = {}", Rc::strong_count(&shared));
    {
        let _a = Rc::clone(&shared); // clone Rc = tăng bộ đếm, KHÔNG copy dữ liệu
        let _b = Rc::clone(&shared);
        println!("trong scope             = {}", Rc::strong_count(&shared));
    }
    println!("sau khi ra khỏi scope   = {}", Rc::strong_count(&shared));

    // 4. RefCell<T>: "interior mutability" — sửa dữ liệu qua tham chiếu bất biến.
    //    Quy tắc mượn được kiểm tra lúc CHẠY (sai thì panic) thay vì lúc biên dịch.
    let cell = RefCell::new(vec![1, 2, 3]);
    cell.borrow_mut().push(4); // mượn khả biến dù `cell` không phải `mut`
    println!("RefCell = {:?}", cell.borrow());

    // 5. Rc<RefCell<T>>: nhiều chủ sở hữu VÀ sửa được — mẫu rất hay gặp.
    let balance = Rc::new(RefCell::new(100));
    let wallet_a = Rc::clone(&balance);
    let wallet_b = Rc::clone(&balance);
    *wallet_a.borrow_mut() += 50;
    *wallet_b.borrow_mut() -= 30;
    println!("số dư chung sau 2 giao dịch = {}", balance.borrow());

    // 6. Deref: Box hành xử như tham chiếu tới giá trị bên trong.
    let boxed = Box::new(5);
    println!("Deref: *boxed = {}", *boxed);
}

/// Kiểu đệ quy — không có Box thì compiler không tính được kích thước.
#[derive(Debug)]
enum List {
    Cons(i32, Box<List>),
    Nil,
}

fn sum_list(list: &List) -> i32 {
    match list {
        List::Cons(value, rest) => value + sum_list(rest),
        List::Nil => 0,
    }
}

/// Cây nhị phân tìm kiếm.
#[derive(Debug)]
enum Tree {
    Empty,
    Node {
        value: i32,
        left: Box<Tree>,
        right: Box<Tree>,
    },
}

impl Tree {
    fn insert(&mut self, x: i32) {
        match self {
            Tree::Empty => {
                *self = Tree::Node {
                    value: x,
                    left: Box::new(Tree::Empty),
                    right: Box::new(Tree::Empty),
                };
            }
            Tree::Node { value, left, right } => {
                if x < *value {
                    left.insert(x);
                } else if x > *value {
                    right.insert(x);
                }
                // x == value -> bỏ qua, không cho trùng
            }
        }
    }

    fn contains(&self, x: i32) -> bool {
        match self {
            Tree::Empty => false,
            Tree::Node { value, left, right } => {
                if x == *value {
                    true
                } else if x < *value {
                    left.contains(x)
                } else {
                    right.contains(x)
                }
            }
        }
    }

    /// Duyệt in-order -> danh sách đã sắp xếp tăng dần.
    fn in_order(&self) -> Vec<i32> {
        match self {
            Tree::Empty => Vec::new(),
            Tree::Node { value, left, right } => {
                let mut result = left.in_order();
                result.push(*value);
                result.extend(right.in_order());
                result
            }
        }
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
    fn test_sum_list() {
        let l = List::Cons(1, Box::new(List::Cons(2, Box::new(List::Nil))));
        assert_eq!(sum_list(&l), 3);
        assert_eq!(sum_list(&List::Nil), 0);
    }

    #[test]
    fn test_tree() {
        let mut t = Tree::Empty;
        for x in [5, 2, 8, 2] {
            t.insert(x);
        }
        assert_eq!(t.in_order(), vec![2, 5, 8]); // trùng bị bỏ qua
        assert!(t.contains(8));
        assert!(!t.contains(3));
    }

    #[test]
    fn test_rc_refcell() {
        let x = Rc::new(RefCell::new(0));
        let y = Rc::clone(&x);
        *y.borrow_mut() += 7;
        assert_eq!(*x.borrow(), 7);
        assert_eq!(Rc::strong_count(&x), 2);
    }
}
