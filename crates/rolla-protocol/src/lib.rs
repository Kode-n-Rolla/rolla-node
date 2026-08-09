mod errors;

use crate::errors::ProtocolError;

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

pub const CURRENT_PROTOCOL_VERSION: ProtocolVersion = ProtocolVersion(1);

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
}
