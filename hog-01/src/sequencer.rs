use std::io;

pub struct SequencerState {
    last_seq: u64,
}

impl SequencerState {
    pub fn new() -> Self {
        Self {
            last_seq: 0,
        }
    }

    pub fn next_seq(&mut self) -> io::Result<u64> {
        self.last_seq = self.last_seq
            .checked_add(1)
            .ok_or_else(|| {
                io::Error::other("sequence overflow")
            })?;

        Ok(self.last_seq)
    }
}