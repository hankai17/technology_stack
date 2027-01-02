enum ControlFlow<B, C = ()> {	// Rust 的泛型枚举（enum）+ 默认泛型参数语法
    Continue(C),
    Break(B),
}

enum Option<T> {
    Some(T),
    None,
}

enum Result<T, E> {
    Ok(T),
    Err(E),
}

enum Status { 					// C/C++ 中的枚举不能携带数据 只能表示状态，本质上对应整数值
    Success,
    Error
};

enum Status {					// 既能表示状态，又能携带不同类型的数据。
    Success(i32),
    Error(String),
}

let a = Status::Success(100);
let b = Status::Error(String::from("执行失败"));
								// Rust 的 enum 在概念上更接近 C++ 的 std::variant，也称为带标签联合体（Tagged Union）。
								// std::variant 和 std::bind 都会用到可变参数模板、模板递归、参数包展开等技术
