
struct Foo<'a> {
    parent: &'a i32,	// 一般结构体中定义引用时 则必须关联生命周期
}

fn test() {
	let foo;
	{
	    let x = 10;
	    foo = Foo { parent: &x };
	}
	
	// x 已经销毁
	println!("{}", foo.parent);
	// 这就产生了悬垂引用问题。
	// foo 还想访问 x，但是 x 已经不存在了。
	// Rust 必须在编译阶段确保：
	// Foo 的存活时间不能超过它所引用的数据的有效时间。 这就是 'a 的作用。
	//	引用必须在生命周期 'a 内有效
}

