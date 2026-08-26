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

pub(crate) type TcpResult<T> = Result<T, TcpTransportError>;

pub(crate) fn bind_listener(address: std::net::SocketAddr) -> TcpResult<std::net::TcpListener> {
    let listener = std::net::TcpListener::bind(address)?;

    Ok(listener)
}

fn decode_frame(bytes: &[u8]) -> TcpResult<rolla_protocol::Frame> {
    let frame = rolla_protocol::Frame::decode(bytes)?;

    Ok(frame)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rolla_protocol::{Frame, FrameKind, ProtocolError};
    use std::io::ErrorKind::ConnectionRefused;

    fn encoded_test_frame() -> Vec<u8> {
        Frame::new(FrameKind::TestMessage, vec![104, 105])
            .unwrap()
            .encode()
    }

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

    #[test]
    fn converts_io_error() {
        let io_error =
            std::io::Error::new(std::io::ErrorKind::ConnectionRefused, "connection refused");
        let tcp_error = TcpTransportError::from(io_error);

        match tcp_error {
            TcpTransportError::Io(inner) => {
                assert_eq!(inner.kind(), ConnectionRefused);
            }
            other => panic!("expected io error, got {:?}", other),
        }
    }

    #[test]
    fn decode_frame_converts_protocol_error() {
        let mut encoded_frame = encoded_test_frame();
        encoded_frame[rolla_protocol::PROTOCOL_VERSION_LEN] = 255;

        let result = decode_frame(&encoded_frame);

        match result {
            Err(TcpTransportError::Protocol(inner)) => {
                assert_eq!(inner, ProtocolError::UnknownFrameKind(255));
            }
            other => panic!("expected UnknownFrameKind error, got {:?}", other),
        }
    }

    #[test]
    fn create_listener() {
        let addr = std::net::SocketAddr::from(([127, 0, 0, 1], 0));

        let listener = bind_listener(addr).unwrap();
        let local_addr = listener.local_addr().unwrap();

        assert_ne!(local_addr.port(), 0);
    }
}
