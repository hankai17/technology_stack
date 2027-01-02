//Rust 内部可变性的4 大核心技术

use std::cell::Cell;
struct Foo {
    count: Cell<usize>,							// 1.Cell<T> —— 单线程、值语义、无运行时开销
}                                               //  能存 Copy 类型（数字、bool），不能存 Arc<Mutex> 这种非 Copy 类型
impl Foo {                                      //  Arc 不是copy类型: 这里的copy是POD那种按位copy arc不提供这种copy  // arc 有 clone trait 注意区别
    // 注意：是 &self，不是 &mut self
    fn add(&self) {
        self.count.set(self.count.get() + 1);
    }
}


use std::cell::RefCell;
struct Foo {
    data: RefCell<Vec<i32>>,					// 2.RefCell<T> —— 单线程、借用检查运行时执行
}												//	适合非 Copy 大类型 运行时检查借用规则（违反则 panic）
impl Foo {
    fn push(&self, v: i32) {
        self.data.borrow_mut().push(v); // 运行时获取可变借用
    }
}

/*
let mut x = 5;
let a = &x;
let b = &mut x; // 编译期检查借用 编译器直接报错：不能同时拥有可变 + 不可变引用


let x = RefCell::new(5);
let a = x.borrow();
let b = x.borrow_mut(); // 编译通过！运行时 panic！ 把编译期检查 → 推迟到运行时
*/

use std::sync::Mutex;
struct Selector {
    events_map: Mutex<HashMap<i32, JobEntry>>,	// 3.多线程、独占访问、安全可写
}
impl Selector {
    fn insert(&self, fd: i32, job: JobEntry) {
        let mut map = self.events_map.lock().unwrap();
        map.insert(fd, job);
    }
}

#[repr(transparent)]
pub struct UnsafeCell<T: ?Sized> {				// 4. 底层全部都是用 UnsafeCell 实现的
    value: T,									//	绕过编译期BC
}
impl<T> UnsafeCell<T> {
    pub const fn new(value: T) -> Self;
    pub fn get(&self) -> *mut T; 				// 核心: 把&UnsafeCell<T> 变成*mut T // 其实底层用的就是 as *const as *mut 只不过这个是编译器的只读引用转换到可变引用的原语  一般的强转会绕过BC 编译器认为原始数据仍是只读的 可能会做优化 eg: day01/21ref.rs
}


// 编译器无法静态验证所有可能的别名和修改模式
// 编译期无法知道锁的获取顺序和释放时机，必须运行时检查/同步
// 
// Cell<T> 就是 Rust 在单线程场景下，通过值的复制和替换，实现无需运行时借用检查的内部可变性机制，底层基于 UnsafeCell<T> 实现。

//使用场景	选择
//单线程，整体替换值	Cell<T>
//单线程，需要借用内部数据进行修改	RefCell<T>
//多线程，简单数值修改	AtomicUsize 等
//多线程，复杂数据修改	Mutex<T>
//多线程，转移 Box 所有权	Tokio 的 AtomicCell<T>
//它们都有一个共同特点：可以通过共享引用 &self 修改内部数据。
