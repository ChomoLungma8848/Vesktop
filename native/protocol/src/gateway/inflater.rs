//! `zlib-stream` transport decompression.
//!
//! With `compress=zlib-stream` the gateway sends a *single* zlib stream split
//! across many binary frames, using a shared sliding-window dictionary. So we
//! must keep **one** [`Decompress`] context alive for the whole connection and
//! never reset it. A logical message is complete when the running buffer ends
//! with the 4-byte flush marker `00 00 FF FF`.

use flate2::{Decompress, FlushDecompress, Status};

const ZLIB_SUFFIX: [u8; 4] = [0x00, 0x00, 0xFF, 0xFF];

pub struct Inflater {
    decompress: Decompress,
    /// Accumulated compressed bytes for the in-flight logical message.
    compressed: Vec<u8>,
    /// Reused decompression scratch buffer.
    scratch: Vec<u8>,
}

impl Default for Inflater {
    fn default() -> Self {
        Self::new()
    }
}

impl Inflater {
    pub fn new() -> Self {
        Self {
            decompress: Decompress::new(true), // expect a zlib header
            compressed: Vec::with_capacity(32 * 1024),
            scratch: vec![0u8; 32 * 1024],
        }
    }

    /// Feed one binary gateway frame.
    ///
    /// Returns `Ok(Some(bytes))` once the running buffer ends in the flush
    /// marker (a full message), or `Ok(None)` while still buffering.
    pub fn extend(&mut self, bytes: &[u8]) -> Result<Option<Vec<u8>>, flate2::DecompressError> {
        self.compressed.extend_from_slice(bytes);

        let len = self.compressed.len();
        if len < ZLIB_SUFFIX.len() || self.compressed[len - 4..] != ZLIB_SUFFIX {
            return Ok(None);
        }

        let mut out = Vec::with_capacity(len * 3);
        let mut offset = 0usize;
        loop {
            let before_in = self.decompress.total_in();
            let before_out = self.decompress.total_out();
            let status = self.decompress.decompress(
                &self.compressed[offset..],
                &mut self.scratch,
                FlushDecompress::Sync,
            )?;
            offset += (self.decompress.total_in() - before_in) as usize;
            let produced = (self.decompress.total_out() - before_out) as usize;
            out.extend_from_slice(&self.scratch[..produced]);

            match status {
                Status::StreamEnd => break,
                // No more input to consume and nothing more produced: done.
                _ if offset >= self.compressed.len() && produced == 0 => break,
                _ => {}
            }
        }

        // The dictionary state lives in `self.decompress`; the raw compressed
        // bytes are fully consumed, so drop them to bound memory.
        self.compressed.clear();
        Ok(Some(out))
    }
}
