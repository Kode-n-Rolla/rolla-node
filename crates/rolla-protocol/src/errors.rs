#[derive(Debug, PartialEq, Eq)]
pub enum ProtocolError {
    UnsupportedProtocolVersion(u16),
}
