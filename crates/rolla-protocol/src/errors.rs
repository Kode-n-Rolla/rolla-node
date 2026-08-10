#[derive(Debug, PartialEq, Eq)]
pub enum ProtocolError {
    UnsupportedProtocolVersion(u16),
    UnknownFrameKind(u8),
    OversizedFramePayload { len: usize, max: usize },
}
