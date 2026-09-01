use std::io::Write;

use crate::transport::TransportResult;

pub(crate) fn bind_listener(
    address: std::net::SocketAddr,
) -> TransportResult<std::net::TcpListener> {
    let listener = std::net::TcpListener::bind(address)?;

    Ok(listener)
}

fn decode_frame(bytes: &[u8]) -> TransportResult<rolla_protocol::Frame> {
    let frame = rolla_protocol::Frame::decode(bytes)?;

    Ok(frame)
}

pub(crate) fn write_frame(
    stream: &mut std::net::TcpStream,
    frame: &rolla_protocol::Frame,
) -> TransportResult<()> {
    write_frame_to(stream, frame)
}

fn write_frame_to<W: Write>(
    writer: &mut W,
    frame: &rolla_protocol::Frame,
) -> TransportResult<()> {
    let encoded_frame = frame.encode();

    writer.write_all(&encoded_frame)?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::transport::TransportError;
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
        let tcp_error = TransportError::from(protocol_error);

        match tcp_error {
            TransportError::Protocol(inner) => {
                assert_eq!(inner, ProtocolError::UnknownFrameKind(137))
            }
            other => panic!("expected protocol error, got {:?}", other),
        }
    }

    #[test]
    fn converts_io_error() {
        let io_error =
            std::io::Error::new(std::io::ErrorKind::ConnectionRefused, "connection refused");
        let tcp_error = TransportError::from(io_error);

        match tcp_error {
            TransportError::Io(inner) => {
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
            Err(TransportError::Protocol(inner)) => {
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

    #[test]
    fn write_frame_to_writer() {
        let mut output = Vec::new();
        let frame = Frame::new(FrameKind::TestMessage, vec![104, 105]).unwrap();

        write_frame_to(&mut output, &frame).unwrap();

        assert_eq!(output, frame.encode());
    }
}
