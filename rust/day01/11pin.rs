struct Data {
    value: i32,
    ptr: *const i32,
}

ptr = &value	// 即指向自身

				// 如果对象被移动到另一个地址 则ptr仍指向原来的地址
				// 破坏内部引用关系。 因此需要 Pin。
				// Pin 固定的是所指对象，持有它的指针对象本身仍然可以移动



// Unpin
