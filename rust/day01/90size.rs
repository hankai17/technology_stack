fn test<T: ?Sized>(value: &T) {
}

// ?Sized 表示放宽默认的 Sized 约束，允许 T 是动态大小类型。
// 可以接受: test("hello"); 这些称为动态大小类型，DST
//      eg: str [u8] dyn AsyncRead
