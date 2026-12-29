fn test1<T>(_x: T) {}

fn test2<T>(_x: &mut T) {}


let mut a = 10; // 发生 Move
let x = &mut a;
test1(x);   // 改成 test1(&mut *x);  *x = 20; 则ok 即显示的reborrow:
            //      let temp = &mut *y; // 创建新的可变引用
            //      test(temp);         // move 的是 temp
            //      *y = 20;            // 原引用恢复可用
            //  两种情况下，泛型 T 都推导为 &mut i32，而且都发生了 Move。 区别仅在于 Move 的对象不同(一个是 move原引用 一个move新引用)。
*x = 20; // ❌ x 已经被移动


let mut a = 10; // 发生 Reborrow
let x = &mut a;
test2(x);   // 等价于test2(&mut *x);
*x = 20; // ✅



