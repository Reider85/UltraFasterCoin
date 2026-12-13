//! Length-prefixed framing: `u32` длина → проверка лимита → payload.
//!
//! Длина проверяется ДО аллокации буфера (инвариант #8, ADR-0009).
//! См. ARCHITECT.md §3.11.

use crate::{error::Error, limits::MAX_MESSAGE_SIZE};

/// Число байт заголовка (`u32` little-endian).
pub const HEADER_LEN: usize = 4;

/// Кодирует payload в кадр с length-prefix.
pub fn encode(payload: &[u8]) -> Result<Vec<u8>, Error> {
    if payload.is_empty() {
        return Err(Error::ZeroLength);
    }
    if payload.len() > MAX_MESSAGE_SIZE {
        return Err(Error::FrameTooLarge {
            len: payload.len(),
            max: MAX_MESSAGE_SIZE,
        });
    }

    let len = u32::try_from(payload.len()).unwrap_or(u32::MAX);
    let mut out = Vec::with_capacity(HEADER_LEN + payload.len());
    out.extend_from_slice(&len.to_le_bytes());
    out.extend_from_slice(payload);
    Ok(out)
}

/// Декодирует один кадр из среза; лимит проверяется до аллокации.
pub fn decode(bytes: &[u8]) -> Result<Vec<u8>, Error> {
    if bytes.len() < HEADER_LEN {
        return Err(Error::UnexpectedEof {
            need: HEADER_LEN,
            got: bytes.len(),
        });
    }

    let mut header = [0u8; HEADER_LEN];
    header.copy_from_slice(&bytes[..HEADER_LEN]);
    let len = usize::try_from(u32::from_le_bytes(header)).unwrap_or(usize::MAX);

    if len == 0 {
        return Err(Error::ZeroLength);
    }
    if len > MAX_MESSAGE_SIZE {
        return Err(Error::FrameTooLarge {
            len,
            max: MAX_MESSAGE_SIZE,
        });
    }

    let available = bytes.len() - HEADER_LEN;
    if len > available {
        return Err(Error::UnexpectedEof {
            need: HEADER_LEN + len,
            got: bytes.len(),
        });
    }

    Ok(bytes[HEADER_LEN..HEADER_LEN + len].to_vec())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    Header,
    Payload,
}

/// Потоковый декодер кадра для TCP (state machine без async-runtime).
#[derive(Debug)]
pub struct StreamingDecoder {
    header: [u8; HEADER_LEN],
    header_filled: usize,
    expected: usize,
    payload: Vec<u8>,
    state: State,
    pending: Vec<u8>,
}

impl Default for StreamingDecoder {
    fn default() -> Self {
        Self::new()
    }
}

impl StreamingDecoder {
    /// Создаёт пустой декодер.
    pub fn new() -> Self {
        Self {
            header: [0u8; HEADER_LEN],
            header_filled: 0,
            expected: 0,
            payload: Vec::new(),
            state: State::Header,
            pending: Vec::new(),
        }
    }

    /// Подаёт очередной кусок TCP-потока; `Some(payload)` — готовый кадр.
    ///
    /// Остаток после готового кадра сохраняется и обрабатывается следующим вызовом.
    pub fn push(&mut self, input: &[u8]) -> Result<Option<Vec<u8>>, Error> {
        if !self.pending.is_empty() {
            let mut combined = std::mem::take(&mut self.pending);
            combined.extend_from_slice(input);
            return self.push(&combined);
        }

        let mut input = input;
        loop {
            match self.state {
                State::Header => {
                    let need = HEADER_LEN - self.header_filled;
                    let take = need.min(input.len());
                    self.header[self.header_filled..self.header_filled + take]
                        .copy_from_slice(&input[..take]);
                    self.header_filled += take;
                    input = &input[take..];

                    if self.header_filled < HEADER_LEN {
                        return Ok(None);
                    }

                    let len =
                        usize::try_from(u32::from_le_bytes(self.header)).unwrap_or(usize::MAX);
                    if len == 0 {
                        return Err(Error::ZeroLength);
                    }
                    if len > MAX_MESSAGE_SIZE {
                        return Err(Error::FrameTooLarge {
                            len,
                            max: MAX_MESSAGE_SIZE,
                        });
                    }

                    self.expected = len;
                    self.payload = Vec::with_capacity(len);
                    self.state = State::Payload;
                }
                State::Payload => {
                    let need = self.expected - self.payload.len();
                    let take = need.min(input.len());
                    self.payload.extend_from_slice(&input[..take]);
                    input = &input[take..];

                    if self.payload.len() < self.expected {
                        return Ok(None);
                    }

                    let frame = std::mem::take(&mut self.payload);
                    self.header_filled = 0;
                    self.expected = 0;
                    self.state = State::Header;
                    if !input.is_empty() {
                        self.pending.extend_from_slice(input);
                    }
                    return Ok(Some(frame));
                }
            }
        }
    }
}
