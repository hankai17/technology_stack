struct Core {
    count: usize,
    name: String,
}

// Send 是 Rust 的一个标记 Trait，通常由编译器自动实现。
// Core 类型实现了 Send 这个 Trait(因为 usize 和 String 都实现了 Send，所以 Core 也会自动实现 Send)，
//	允许它的所有权安全地跨线程转移。

类型	能否跨线程传递
Core		✅
Box<Core>	✅
&mut Core	✅，还要满足生命周期要求 eg: 6.0closure.rs
&Core		需要 Core: Sync   Sync：允许跨线程共享引用
