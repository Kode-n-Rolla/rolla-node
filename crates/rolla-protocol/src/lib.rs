mod errors;

use crate::errors::ProtocolError;

pub const CURRENT_PROTOCOL_VERSION: ProtocolVersion = ProtocolVersion(1);
pub const MAX_FRAME_PAYLOAD_LEN: usize = 255;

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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FrameKind {
    TestMessage,
}

impl FrameKind {
    pub fn from_u8(raw: u8) -> Result<Self, ProtocolError> {
        match raw {
            1 => Ok(Self::TestMessage),
            other => Err(ProtocolError::UnknownFrameKind(other)),
        }
    }

    pub fn as_u8(self) -> u8 {
        match self {
            Self::TestMessage => 1,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Frame {
    version: ProtocolVersion,
    kind: FrameKind,
    payload: Vec<u8>,
}

impl Frame {
    pub fn new(kind: FrameKind, payload: Vec<u8>) -> Result<Self, ProtocolError> {
        if payload.len() > MAX_FRAME_PAYLOAD_LEN {
            return Err(ProtocolError::OversizedFramePayload {
                len: payload.len(),
                max: MAX_FRAME_PAYLOAD_LEN,
            });
        }

        Ok(Frame {
            version: CURRENT_PROTOCOL_VERSION,
            kind,
            payload,
        })
    }

    pub fn version(&self) -> ProtocolVersion {
        self.version
    }

    pub fn kind(&self) -> FrameKind {
        self.kind
    }

    pub fn payload(&self) -> &[u8] {
        &self.payload
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validate_protocol_version() {
        let first_version = ProtocolVersion::new(1);

        assert_eq!(first_version.validate(), Ok(()));

        let second_version = ProtocolVersion::new(2);

        assert_eq!(
            second_version.validate(),
            Err(ProtocolError::UnsupportedProtocolVersion(2))
        );
    }

    #[test]
    fn returns_raw_version_value() {
        let third = ProtocolVersion::new(3);
        let fourth = ProtocolVersion::new(4);

        assert_eq!(third.raw(), 3);
        assert_eq!(fourth.raw(), 4);
    }

    #[test]
    fn validate_frame_kind() {
        assert_eq!(FrameKind::from_u8(1), Ok(FrameKind::TestMessage));
        assert_eq!(
            FrameKind::from_u8(255),
            Err(ProtocolError::UnknownFrameKind(255))
        );
        assert_eq!(FrameKind::TestMessage.as_u8(), 1);
    }

    #[test]
    fn creates_frame_with_current_version() {
        let payload = vec![1];
        let frame = Frame::new(FrameKind::TestMessage, payload).unwrap();

        assert_eq!(frame.version(), CURRENT_PROTOCOL_VERSION);
        assert_eq!(frame.kind(), FrameKind::TestMessage);
        assert_eq!(frame.payload(), &[1]);
    }

    #[test]
    fn rejects_payload_larger_than_max() {
        let big_payload = vec![0; MAX_FRAME_PAYLOAD_LEN + 1];
        let frame = Frame::new(FrameKind::TestMessage, big_payload);

        assert_eq!(
            frame,
            Err(ProtocolError::OversizedFramePayload {
                len: MAX_FRAME_PAYLOAD_LEN + 1,
                max: MAX_FRAME_PAYLOAD_LEN,
            })
        )
    }

    #[test]
    fn payload_accessor_returns_original_bytes() {
        let payload = vec![1, 2, 3];
        let frame = Frame::new(FrameKind::TestMessage, payload).unwrap();

        assert_eq!(frame.payload(), &[1, 2, 3]);
    }
}
