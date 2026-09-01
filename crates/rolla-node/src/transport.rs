#[derive(Debug)]
pub(crate) enum TransportError {
    Io(std::io::Error),
    Protocol(rolla_protocol::ProtocolError),
}

impl From<std::io::Error> for TransportError {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error)
    }
}

pub(crate) type TransportResult<T> = Result<T, TransportError>;

impl From<rolla_protocol::ProtocolError> for TransportError {
    fn from(error: rolla_protocol::ProtocolError) -> Self {
        Self::Protocol(error)
    }
}
