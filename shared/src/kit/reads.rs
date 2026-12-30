//! Reading a kit from the keyboard, block by block, and asking again for one lost.

use super::*;

impl Kit {
    /// To be read from keyboard part `part` (read `read`): the blocks not
    /// back yet, `shown` first. What came back of an earlier read of the
    /// same kit stays.
    pub(crate) fn ask(&mut self, part: u8, read: u32, shown: u8) {
        self.tries.clear();
        self.reading = Some(part);
        self.read_id = read;
        self.queue = read_order(shown)
            .filter(|block| !self.received.contains(block))
            .collect();
        self.out = 0;
    }

    /// The next blocks to ask for, so that at most [`AT_ONCE`] are out.
    pub(crate) fn next_blocks(&mut self) -> Vec<u8> {
        let mut next = Vec::new();
        while self.out < AT_ONCE {
            let Some(block) = self.queue.pop_front() else {
                break;
            };
            self.out += 1;
            next.push(block);
        }
        next
    }

    /// A key to have soon (one shown): asked for next, if it's still to ask.
    pub(crate) fn prefer(&mut self, key: u8) {
        if let Some(at) = self.queue.iter().position(|&block| block == key) {
            self.queue.remove(at);
            self.queue.push_front(key);
        }
    }

    /// Blocks are asked for and not all back.
    pub(crate) const fn waiting(&self) -> bool {
        self.out > 0
    }

    /// A block asked for whose reply was lost: asked for again first.
    pub(crate) fn lost(&mut self, block: u8) {
        // Given up already: the other blocks out go with it.
        if self.failed || self.received.contains(&block) || self.queue.contains(&block) {
            return;
        }
        let tries = self.tries.entry(block).or_default();
        if *tries >= RETRIES {
            self.failed = true;
            self.reading = None;
            self.queue.clear();
            self.out = 0;
            return;
        }
        *tries += 1;
        self.queue.push_front(block);
        self.out = self.out.saturating_sub(1);
    }

    /// Lets a failed read be asked again.
    pub(crate) fn retry(&mut self) {
        self.failed = false;
        self.tries.clear();
    }

    /// Part of the kit came back. True once its block is whole, the first
    /// time (another link may answer too).
    pub(crate) fn receive(&mut self, block: u8, index: usize, data: &[u8]) -> bool {
        if self.read.is_some() {
            return false;
        }
        self.incoming.fill(block, index, data);
        self.heard = self.heard.wrapping_add(1);
        // Whole once every byte has come: a reply lost before the last
        // one leaves it partly back.
        let size = block_size(block);
        let bytes = self
            .arrived
            .entry(block)
            .or_insert_with(|| alloc::vec![false; size]);
        for slot in bytes.iter_mut().skip(index).take(data.len()) {
            *slot = true;
        }
        let whole = bytes.iter().all(|&byte| byte);
        if whole {
            self.arrived.remove(&block);
        }
        let done = whole && self.received.insert(block);
        if done {
            self.out = self.out.saturating_sub(1);
        }
        if blocks().all(|block| self.received.contains(&block)) {
            self.read = Some(core::mem::take(&mut self.incoming));
            self.received.clear();
            self.queue.clear();
            self.reading = None;
        }
        done
    }
}
