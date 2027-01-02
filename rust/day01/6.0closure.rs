{
    let mut x = 10;
    std::thread::scope(|s| {        // Rust 会根据闭包内部的使用方式，自动推导捕获方式。
                                    //  这里需要修改 x，所以捕获的是 &mut x。
        s.spawn(|| x += 1);
    });
}

	
{
	let mut x = 10;
	std::thread::scope(|s| {
	    let r = &mut x;				// 跟上面写法等价
	    s.spawn(move || {
	        *r += 1;
	    });
		// 闭包执行结束
	});	// 在这里自动等待所有子线程结束（join） // scope 通过限制子线程的存活时间，保证了被借用对象的生命周期安全
}

{
	let mut x = 10;
	let r = &mut x;
	std::thread::spawn(move || {	// 虽然引用已经移动到了子线程，但它指向的 x 依然在主线程的栈上。
									// 如果主线程所在函数提前返回，x 就被销毁了，而子线程可能仍然在使用它。
									// 因此编译器拒绝，move 无法延长被引用对象的生命周期
	    *r += 1;
	});
}

{
	let mut x = 10;
	let handle = std::thread::spawn(move || {	// 因为 i32 实现了 Copy，子线程拿到的是独立的副本
	    x += 1;
	    x
	});
	
	println!("{}", handle.join().unwrap()); // 11
	println!("{}", x);                      // 10
}
