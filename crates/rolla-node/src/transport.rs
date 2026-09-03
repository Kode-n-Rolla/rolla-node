pub(crate) type TransportResult<T> = Result<T, TransportError>;

impl From<rolla_protocol::ProtocolError> for TransportError {
    fn from(error: rolla_protocol::ProtocolError) -> Self {
        Self::Protocol(error)
    }
}

#[derive(Debug)]
pub(crate) enum TransportError {
    Io(std::io::Error),
    Protocol(rolla_protocol::ProtocolError),
}

impl std::fmt::Display for TransportError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(error) => write!(formatter, "I/O error: {error}"),
            Self::Protocol(error) => write!(formatter, "protocol error: {error:?}"),
        }
    }
}

impl From<std::io::Error> for TransportError {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error)
    }
}
