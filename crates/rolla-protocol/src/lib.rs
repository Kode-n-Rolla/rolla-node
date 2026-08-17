mod errors;
mod frame;

pub use crate::errors::ProtocolError;
pub use frame::{
    FRAME_HEADER_LEN, FRAME_KIND_LEN, FRAME_PAYLOAD_LEN_LEN, Frame, FrameKind,
    MAX_FRAME_PAYLOAD_LEN, PROTOCOL_VERSION_LEN,
};

pub const CURRENT_PROTOCOL_VERSION: ProtocolVersion = ProtocolVersion(1);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProtocolVersion(u16);

impl ProtocolVersion {
    pub fn new(raw: u16) -> Self {
        ProtocolVersion(raw)
    }

    pub fn raw(self) -> u16 {
        self.0
    }

    pub fn validate(self) -> Result<(), ProtocolError> {
        if self == CURRENT_PROTOCOL_VERSION {
            Ok(())
        } else {
            Err(ProtocolError::UnsupportedProtocolVersion(self.0))
        }
    }
}
