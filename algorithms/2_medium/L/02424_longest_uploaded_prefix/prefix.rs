struct LUPrefix {
    seen: Vec<bool>,
    idx: usize,
}


/** 
 * `&self` means the method takes an immutable reference.
 * If you need a mutable reference, change it to `&mut self` instead.
 */
impl LUPrefix {

    fn new(n: i32) -> Self {
        let n = n as usize;
        let mut seen = vec![false; n + 2];
        seen[0] = true;

        Self {
            seen: seen,
            idx: 0,
        }
    }
    
    fn upload(&mut self, video: i32) {
        assert!(video > 0);
        let video = video as usize;
        self.seen[video] = true;

        while self.seen[self.idx + 1] {
            self.idx += 1;
        }
    }
    
    fn longest(&self) -> i32 {
        self.idx as i32
    }
}

/**
 * Your LUPrefix object will be instantiated and called as such:
 * let obj = LUPrefix::new(n);
 * obj.upload(video);
 * let ret_2: i32 = obj.longest();
 */
