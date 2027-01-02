let a = 10;
let b = a;           // Copy，a 仍然有效

let x = Box::new(10);
let y = x;           // Move，x 不再可用
//原来的 x 失去了所有权，编译器禁止继续使用它，但并不意味着它的指针内容被清零。
//当 y 被析构时，堆内存才会被释放

Box<T>	独占拥有一个堆对象
Box<LargeStruct>	避免频繁搬运大型对象
Box<dyn Trait>	动态多态、类型擦除
Option<Box<Node>>	链表、树等递归结构
Pin<Box<Future类型>>	固定 Future 的内存地址
RefCell<Option<Box<T>>>	通过共享引用取走或放回对象
Mutex<Option<Box<T>>>	多线程下转移对象所有权

fn run(&self, mut core: Box<Core>)
fn run(&self, core: Box<Core>)
fn run(&self, core: &mut Box<Core>)
区别

能力	            mut core: Box<Core>	    core: Box<Core>	        core: &mut Box<Core>
拥有 Box 所有权	    ✅	                        ✅	                ❌
修改 Core 内部字段	✅	                        ❌	                ✅
给变量 core 重新赋值	✅	                    ❌	                ❌
直接移走 Box	    ✅	                        ✅	                ❌
调用结束后，调用者仍可使用原变量	❌	        ❌	                ✅
