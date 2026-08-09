mod errors;

use crate::errors::ProtocolError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProtocolVersion(u16);

impl ProtocolVersion {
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
        let first_version = ProtocolVersion(1);

        assert_eq!(first_version.validate(), Ok(()));

        let second_version = ProtocolVersion(2);

        assert_eq!(
            second_version.validate(),
            Err(ProtocolError::UnsupportedProtocolVersion(2))
        );
    }
}
