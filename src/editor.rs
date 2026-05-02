pub struct Editor {
    pub buffer: Vec<String>,
    pub cursor: (usize, usize),
}

impl Editor {
    pub fn new() -> Self {
        Self {
            buffer: vec![String::new()],
            cursor: (0, 0),
        }
    }

    pub fn insert_char(&mut self, val: char) {
        let (row, col) = self.cursor;
        self.buffer[row].insert(col, val);
        self.cursor.1 += 1;
    }

    pub fn delete(&mut self) {
        let (row, col) = self.cursor;

        if col > 0 {
            self.buffer[row].remove(col - 1);
            self.cursor.1 -= 1;
        } else if row > 0 {
            let curr_line = self.buffer.remove(row);
            let prev_line = &mut self.buffer[row - 1];
            self.cursor.0 -= 1;
            self.cursor.1 = prev_line.len();
            prev_line.push_str(&curr_line);
        }
    }

    pub fn move_up(&mut self) {
        if self.cursor.0 > 0 {
            self.cursor.0 -= 1;
            self.cursor.1 = self.cursor.1.min(self.buffer[self.cursor.0].len());
        }
    }
    pub fn move_left(&mut self) {
        if self.cursor.1 > 0 {
            self.cursor.1 -= 1;
        } else if self.cursor.0 > 0 {
            self.cursor.0 -= 1;
            self.cursor.1 = self.buffer[self.cursor.0].len();
        }
    }

    pub fn move_down(&mut self) {
        if self.cursor.0 < self.buffer.len() - 1 {
            self.cursor.0 += 1;
            self.cursor.1 = self.cursor.1.min(self.buffer[self.cursor.0].len());
        }
    }

    pub fn move_right(&mut self) {
        let row = self.cursor.0;
        let col = self.cursor.1;

        if col < self.buffer[row].len() {
            self.cursor.1 += 1;
        } else if row + 1 < self.buffer.len() {
            self.cursor.0 += 1;
            self.cursor.1 = 0;
        }
    }
    pub fn insert_newline(&mut self) {
        let (row, col) = self.cursor;
        let right_side = self.buffer[row].split_off(col);
        self.buffer.insert(row + 1, right_side);
        self.cursor.0 += 1;
        self.cursor.1 = 0;
    }
}
