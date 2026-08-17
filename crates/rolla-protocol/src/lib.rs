mod errors;

pub use crate::errors::ProtocolError;

pub const CURRENT_PROTOCOL_VERSION: ProtocolVersion = ProtocolVersion(1);
pub const MAX_FRAME_PAYLOAD_LEN: usize = 255;

// Length for counting bytes for encoding
pub const PROTOCOL_VERSION_LEN: usize = 2;
pub const FRAME_KIND_LEN: usize = 1;
// len from `payload_len`
pub const FRAME_PAYLOAD_LEN_LEN: usize = 4;

pub const FRAME_HEADER_LEN: usize = PROTOCOL_VERSION_LEN + FRAME_KIND_LEN + FRAME_PAYLOAD_LEN_LEN;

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

    pub fn encode(&self) -> Vec<u8> {
        let mut encoded = Vec::with_capacity(FRAME_HEADER_LEN + self.payload.len());

        encoded.extend_from_slice(&self.version.raw().to_be_bytes());
        encoded.push(self.kind.as_u8());

        let payload_len = self.payload.len() as u32;
        encoded.extend_from_slice(&payload_len.to_be_bytes());

        encoded.extend_from_slice(&self.payload);

        encoded
    }

    pub fn decode(bytes: &[u8]) -> Result<Frame, ProtocolError> {
        if bytes.len() < FRAME_HEADER_LEN {
            return Err(ProtocolError::TruncatedFrameHeader {
                len: bytes.len(),
                min: FRAME_HEADER_LEN,
            });
        }

        let raw_version = u16::from_be_bytes([bytes[0], bytes[1]]);
        let version = ProtocolVersion::new(raw_version);
        version.validate()?;

        let kind = FrameKind::from_u8(bytes[2])?;

        let payload_len = u32::from_be_bytes([bytes[3], bytes[4], bytes[5], bytes[6]]) as usize;

        if payload_len > MAX_FRAME_PAYLOAD_LEN {
            return Err(ProtocolError::OversizedFramePayload {
                len: payload_len,
                max: MAX_FRAME_PAYLOAD_LEN,
            });
        }

        let expected_len = FRAME_HEADER_LEN + payload_len;

        if bytes.len() < expected_len {
            return Err(ProtocolError::TruncatedFramePayload {
                expected: expected_len,
                actual: bytes.len(),
            });
        }

        let payload: Vec<u8> = bytes[FRAME_HEADER_LEN..expected_len].to_vec();

        Frame::new(kind, payload)
    }
}

#[cfg(test)]
mod tests {
    use crate::FrameKind::TestMessage;

    use super::*;

    ///////////////////
    //    Helpers    //
    ///////////////////
    fn encoded_test_frame() -> Vec<u8> {
        Frame::new(TestMessage, vec![104, 105]).unwrap().encode()
    }

    fn payload_len_offset() -> usize {
        PROTOCOL_VERSION_LEN + FRAME_KIND_LEN
    }

    ///////////////////
    //     Tests     //
    ///////////////////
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

    #[test]
    fn frame_header_len_is_sum_of_fields() {
        assert_eq!(
            FRAME_HEADER_LEN,
            PROTOCOL_VERSION_LEN + FRAME_KIND_LEN + FRAME_PAYLOAD_LEN_LEN
        );
    }

    #[test]
    fn max_payload_len_fits_in_u32() {
        assert!(u32::try_from(MAX_FRAME_PAYLOAD_LEN).is_ok());
    }

    #[test]
    fn encodes_frame_header_and_payload() {
        let frame = Frame::new(FrameKind::TestMessage, vec![104, 105]).unwrap();

        assert_eq!(frame.encode(), vec![0, 1, 1, 0, 0, 0, 2, 104, 105]);
    }

    #[test]
    fn round_trip() {
        let original = Frame::new(FrameKind::TestMessage, vec![104, 105]).unwrap();
        let encode = original.encode();
        let decode = Frame::decode(&encode).unwrap();

        assert_eq!(original, decode);
    }

    #[test]
    fn reject_truncated_frame_header() {
        let bytes: Vec<u8> = vec![0; FRAME_HEADER_LEN - 1];

        assert_eq!(
            Frame::decode(&bytes),
            Err(ProtocolError::TruncatedFrameHeader {
                len: FRAME_HEADER_LEN - 1,
                min: FRAME_HEADER_LEN,
            })
        )
    }

    #[test]
    fn reject_unsupported_protocol_version() {
        let mut frame_encoded = encoded_test_frame();

        frame_encoded[0..PROTOCOL_VERSION_LEN].copy_from_slice(&2u16.to_be_bytes());

        assert_eq!(
            Frame::decode(&frame_encoded),
            Err(ProtocolError::UnsupportedProtocolVersion(2))
        );
    }

    #[test]
    fn reject_unknown_frame_kind() {
        let mut frame_encoded = encoded_test_frame();
        let invalid_kind = 255;

        frame_encoded[PROTOCOL_VERSION_LEN] = invalid_kind;

        assert_eq!(
            Frame::decode(&frame_encoded),
            Err(ProtocolError::UnknownFrameKind(invalid_kind))
        );
    }

    #[test]
    fn reject_oversized_decoded_payload_len() {
        let mut frame_encoded = encoded_test_frame();
        let oversized_len = (MAX_FRAME_PAYLOAD_LEN + 1) as u32;
        let offset = payload_len_offset();

        frame_encoded[offset..offset + FRAME_PAYLOAD_LEN_LEN]
            .copy_from_slice(&oversized_len.to_be_bytes());

        assert_eq!(
            Frame::decode(&frame_encoded),
            Err(ProtocolError::OversizedFramePayload {
                len: MAX_FRAME_PAYLOAD_LEN + 1,
                max: MAX_FRAME_PAYLOAD_LEN
            })
        );
    }

    #[test]
    fn reject_truncated_frame_payload() {
        let mut frame_encoded = encoded_test_frame();
        let declared_payload_len = 5u32;
        let actual_payload_len = 2usize;
        let offset = payload_len_offset();

        frame_encoded[offset..offset + FRAME_PAYLOAD_LEN_LEN]
            .copy_from_slice(&declared_payload_len.to_be_bytes());

        assert_eq!(
            Frame::decode(&frame_encoded),
            Err(ProtocolError::TruncatedFramePayload {
                expected: FRAME_HEADER_LEN + declared_payload_len as usize,
                actual: FRAME_HEADER_LEN + actual_payload_len
            })
        );
    }
}
