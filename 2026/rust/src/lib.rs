use std::time::Instant;

pub struct ScopeTimer<'a> {
    label: &'a str,
    start: Instant,
}

impl<'a> ScopeTimer<'a> {
    pub fn new(label: &'a str) -> Self {
        Self {
            label,
            start: Instant::now(),
        }
    }
}

impl Drop for ScopeTimer<'_> {
    fn drop(&mut self) {
        println!("[{}] took {:?}", self.label, self.start.elapsed());
    }
}
