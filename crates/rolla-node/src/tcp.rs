#[derive(Debug)]
enum TcpTransportError {
    Io(std::io::Error),                      // tcp/socket error
    Protocol(rolla_protocol::ProtocolError), // frame encoding/decoding/validation error
}

impl From<std::io::Error> for TcpTransportError {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error)
    }
}

impl From<rolla_protocol::ProtocolError> for TcpTransportError {
    fn from(error: rolla_protocol::ProtocolError) -> Self {
        Self::Protocol(error)
    }
}

type TcpResult<T> = Result<T, TcpTransportError>;

fn decode(bytes: &[u8]) -> TcpResult<rolla_protocol::Frame> {
    let frame = rolla_protocol::Frame::decode(bytes)?;

    Ok(frame)
}

#[cfg(test)]
mod test {
    use super::*;
    use rolla_protocol::ProtocolError;

    #[test]
    fn converts_protocol_error() {
        let protocol_error = ProtocolError::UnknownFrameKind(137);
        let tcp_error = TcpTransportError::from(protocol_error);

        match tcp_error {
            TcpTransportError::Protocol(inner) => {
                assert_eq!(inner, ProtocolError::UnknownFrameKind(137))
            }
            other => panic!("expected protocol error, got {:?}", other),
        }
    }
}
