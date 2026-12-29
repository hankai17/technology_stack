pub struct Harness<T: Future, S: 'static> {     // 这里 T: Future 是 trait bound（ trait 约束），
                                                // 读作："T 可以是任何具体类型，只要它实现了 Future trait (即poll函数)"。
                                                // Rust 用 trait 做静态约束

                                                // 这里'static 也是trait bound
                                                // 意思是：如果 T 这个值一直活到程序结束，也不会出现悬垂引用
                                                // 因为 T 内部的每一个字段都是自己拥有数据，或者引用 'static 的东西，没有任何借来的局部数据

}

// rust 没有 c++ 编译期的 sfine 所以即使是静态多态也需要trait 修饰
