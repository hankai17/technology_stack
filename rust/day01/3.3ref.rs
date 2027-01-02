

struct Foo<'a> {
    parent: Option<&'a mut Foo<'a>>,
    value: i32,
}

impl<'a> Foo<'a> {
    fn bar(&mut self) {
        //if let Some(&mut parent) = self.parent {      // failed  // 把self.parent move走了
        if let Some(ref mut parent) = self.parent {     // ok
        //if let Some(parent) = self.parent.as_mut() {  // ok
            parent.bar();
        } else {
            self.value = 1;
        }
    }
}

// https://stackoverflow.com/questions/62960584/do-mutable-references-have-move-semantics

// ============ 最小例子：&mut x vs ref mut x ============
// ① &mut x：拆包装，取出「值」。Copy 类型能取出来：
//     let r = &mut 42;
//     let &mut x = r;   // x: i32 = 42（i32 是 Copy，拷出值）
//
// ② &mut x：非 Copy 类型搬不出 → 报错：
//     let mut s = String::from("hi");
//     let r = &mut s;
//     let &mut x = r;   // error: cannot move out of a mutable reference
//
// ③ ref mut x：拿「可变引用」，永不搬值：
//     let mut v = 42;
//     let ref mut x = v;  // x: &mut i32（reborrow）
//     *x += 1;            // v → 43
//
// 回到上面的 if let：
//     if let Some(&mut parent) = self.parent    → 想把 Foo 搬出来 → 报错
//     if let Some(ref mut parent) = self.parent → parent 是可变引用（reborrow）→ 成功
fn main() {

}

同一操作，两种引用行为不同
        场景	                    &T（共享）	                &mut T（可变）
裸赋值 let y = x;	            copy（拷贝，x 不受影响）	move（转移，x 永久失效）
传参f(y)/方法调用 y.method()	copy（拷贝）	            reborrow（临时借，用完 x 恢复）
带类型注解 let y: &mut _ = x;	    —	                    reborrow
显式 let y = &mut *x;	            —	                    reborrow
MIR 里的标记	            copy _x	赋值 move _x；传参      copy _x（=reborrow）

核心记忆点：
&T：随便传、随便赋值，都只是拷贝（copy）。
&mut T：赋值 = move（永久失效），传参 = reborrow（临时借、用完恢复）。




////////////////////////////////////
// &在等号右边 相当于 c/c++中的*(解引用)的意思

// 通过引用读取 Copy 类型
let x = 10;
let r = &x; // r 类型：&i32
let &y = r; // &y：解构引用。 // y: i32 // i32 实现 Copy，所以复制出 10。

// 通过引用借用非 Copy 类型
let x = Box::new(10);
let r = &x; // r 类型：&Box<i32>
let &ref y = r; // &：解构外层引用。// y: &Box<i32> // ref：通过引用绑定内部的 Box，不移动数据。

// 通过引用直接 Move 非 Copy 类型 
let x = Box::new(10);
let r = &x;
let &y = r; // &y：试图取出内部的 Box。 // Box 不实现 Copy，因此需要 Move。 // 但 r 只是借用，不能移走 x 拥有的数据
            // 这里试图取出引用指向的 Box<i32>，而不是移动引用本身。


// 直接移动可变引用
let x = Box::new(10);
let r = &mut x; // r 类型：&mut Box<i32>
let y = r;  // y 直接接收 r。 // &mut Box<i32> 不实现 Copy，因此发生 Move。 // y: &mut Box<i32> // 这里移动的是可变引用本身，不是 Box 内部的数据 // 移动的是 &mut Box<i32>，也就是引用本身


////////////////////////////////////
声明	        可以重新绑定变量	可以修改指向的对象
let a: T	        否	                通常否
let mut a: T	    是	                是
let a: &T	        否	                通常否
let a: &mut T	    否	                是
let mut a: &mut T	是	                是

