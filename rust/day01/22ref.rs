// cannot borrow `node.job` as mutable, as it is behind a `&` reference
// cannot borrow `**row` as mutable, as it is behind a `&` reference
// 不能借用 &  可以改为借用&mut

struct Row {
	string: String,
}

impl Row {
	fn insert(&mut self, at: u16, c: char) {
		let at = at as usize;
		if at >= self.string.len() {
			self.string.push(c);
		} else {
			self.string.insert(at, c)
		}
	}
}

struct File {
	rows: Vec<Row>,
	filename: Option<String>
}

impl File {
	fn row(&self, index: usize) -> &Row {
	    &self.rows[index]
	}

	fn row_mut(&mut self, index: usize) -> &mut Row {
	    &mut self.rows[index]
	}
	/*
	fn row(&self, index: usize) -> Option<&Row> {
        self.rows.get(index)
    }
    fn row_mut(&mut self, index: usize) -> Option<&mut Row> {
        self.rows.get_mut(index)
    }
    */
}

struct EditorState {
	file: File,
}

fn update_row(mut state: &mut EditorState)  {
	//let row = &state.file.row(0);         // failed
	//let row = &state.file.row_mut(0);     // failed 变成了 &&mut Row 即外面又套了一层 &   // 不是引用折叠成 &Row(不像c++中 右值引用折叠那样) 而是在外层套了一层不可变引用
	let row = &mut state.file.row_mut(0);   // ok // &mut &mut
	let row = state.file.row_mut(0);  		// ok row: &mut Row，直接重借用
	row.insert(0, 'a');
}

fn main() {

}

