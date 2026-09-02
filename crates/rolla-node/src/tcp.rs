use std::io::{Read, Write};

use crate::transport::TransportResult;

/// Binds a TCP listener to the specified address.
pub(crate) fn bind_listener(
    address: std::net::SocketAddr,
) -> TransportResult<std::net::TcpListener> {
    let listener = std::net::TcpListener::bind(address)?;

    Ok(listener)
}

/// Writes one encoded protocol frame to a TCP stream.
pub(crate) fn write_frame(
    stream: &mut std::net::TcpStream,
    frame: &rolla_protocol::Frame,
) -> TransportResult<()> {
    write_frame_to(stream, frame)
}

/// Reads one bounded protocol frame from a TCP stream.
pub(crate) fn read_frame(
    stream: &mut std::net::TcpStream,
) -> TransportResult<rolla_protocol::Frame> {
    read_frame_from(stream)
}

fn decode_frame(bytes: &[u8]) -> TransportResult<rolla_protocol::Frame> {
    let frame = rolla_protocol::Frame::decode(bytes)?;

    Ok(frame)
}

fn write_frame_to<W: Write>(writer: &mut W, frame: &rolla_protocol::Frame) -> TransportResult<()> {
    let encoded_frame = frame.encode();

    writer.write_all(&encoded_frame)?;

    Ok(())
}

fn payload_len_from_header(header: &[u8; rolla_protocol::FRAME_HEADER_LEN]) -> usize {
    u32::from_be_bytes([header[3], header[4], header[5], header[6]]) as usize
}

fn validate_payload_len(payload_len: usize) -> TransportResult<()> {
    if payload_len > rolla_protocol::MAX_FRAME_PAYLOAD_LEN {
        return Err(rolla_protocol::ProtocolError::OversizedFramePayload {
            len: payload_len,
            max: rolla_protocol::MAX_FRAME_PAYLOAD_LEN,
        }
        .into());
    }

    Ok(())
}

fn read_frame_header_from<R: Read>(
    reader: &mut R,
) -> TransportResult<[u8; rolla_protocol::FRAME_HEADER_LEN]> {
    let mut header = [0u8; rolla_protocol::FRAME_HEADER_LEN];

    reader.read_exact(&mut header)?;

    Ok(header)
}

fn read_payload_from<R: Read>(reader: &mut R, payload_len: usize) -> TransportResult<Vec<u8>> {
    let mut payload = vec![0u8; payload_len];

    reader.read_exact(&mut payload)?;

    Ok(payload)
}

fn combine_header_and_payload(
    header: [u8; rolla_protocol::FRAME_HEADER_LEN],
    payload: Vec<u8>,
) -> Vec<u8> {
    let mut frame_bytes = Vec::with_capacity(header.len() + payload.len());

    frame_bytes.extend_from_slice(&header);
    frame_bytes.extend_from_slice(&payload);

    frame_bytes
}

fn read_frame_from<R: Read>(reader: &mut R) -> TransportResult<rolla_protocol::Frame> {
    let header = read_frame_header_from(reader)?;
    let payload_len = payload_len_from_header(&header);

    validate_payload_len(payload_len)?;

    let payload = read_payload_from(reader, payload_len)?;
    let frame_bytes = combine_header_and_payload(header, payload);

    decode_frame(&frame_bytes)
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
        let transport_error = TransportError::from(protocol_error);

        match transport_error {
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
        let transport_error = TransportError::from(io_error);

        match transport_error {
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

    #[test]
    fn payload_len_from_header_extracts_length() {
        let frame = Frame::new(FrameKind::TestMessage, vec![104, 105]).unwrap();
        let encoded_frame = frame.encode();

        let header = &encoded_frame[..rolla_protocol::FRAME_HEADER_LEN];
        let header = header.try_into().unwrap();

        let result = payload_len_from_header(header);

        assert_eq!(result, 2);
    }

    #[test]
    fn read_frame_header_from_reads_header() {
        let frame = Frame::new(FrameKind::TestMessage, vec![104, 105]).unwrap();
        let encoded_frame = frame.encode();

        let expected_header: [u8; rolla_protocol::FRAME_HEADER_LEN] = encoded_frame
            [..rolla_protocol::FRAME_HEADER_LEN]
            .try_into()
            .unwrap();
        let mut reader = std::io::Cursor::new(encoded_frame);

        let result = read_frame_header_from(&mut reader).unwrap();

        assert_eq!(result, expected_header);
    }

    #[test]
    fn validate_payload_len_rejects_oversized_length() {
        let payload_len = rolla_protocol::MAX_FRAME_PAYLOAD_LEN + 1;
        let result = validate_payload_len(payload_len);

        match result {
            Err(TransportError::Protocol(ProtocolError::OversizedFramePayload { len, max })) => {
                assert_eq!(len, payload_len);
                assert_eq!(max, rolla_protocol::MAX_FRAME_PAYLOAD_LEN);
            }
            other => panic!("expected Oversized payload error, got {:?}", other),
        }
    }

    #[test]
    fn read_payload_from_reads_exact_payload() {
        let mut reader = std::io::Cursor::new(vec![104, 105]);
        let payload = read_payload_from(&mut reader, 2).unwrap();

        assert_eq!(payload, vec![104, 105]);
    }

    #[test]
    fn combine_header_and_payload_creates_frame_bytes() {
        let header = [0, 1, 1, 0, 0, 0, 2];
        let payload = vec![104, 105];

        let result = combine_header_and_payload(header, payload);

        assert_eq!(result, vec![0, 1, 1, 0, 0, 0, 2, 104, 105]);
    }

    #[test]
    fn read_frame_from_reads_complete_frame() {
        let frame = Frame::new(FrameKind::TestMessage, vec![104, 105]).unwrap();
        let encoded_frame = frame.encode();

        let mut reader = std::io::Cursor::new(encoded_frame);

        let result = read_frame_from(&mut reader).unwrap();

        assert_eq!(result, frame);
    }

    #[test]
    fn read_frame_from_rejects_truncated_header() {
        let mut reader = std::io::Cursor::new(vec![0]);

        let result = read_frame_from(&mut reader);

        match result {
            Err(TransportError::Io(error)) => {
                assert_eq!(error.kind(), std::io::ErrorKind::UnexpectedEof);
            }
            other => panic!("expected unexpected eof, got {:?}", other),
        }
    }

    #[test]
    fn read_frame_from_rejects_truncated_payload() {
        let mut bytes = std::io::Cursor::new(vec![0, 1, 1, 0, 0, 0, 2, 104]);

        let result = read_frame_from(&mut bytes);

        match result {
            Err(TransportError::Io(error)) => {
                assert_eq!(error.kind(), std::io::ErrorKind::UnexpectedEof);
            }
            other => panic!("expected unexpected eof, got {:?}", other),
        }
    }

    #[test]
    fn read_frame_from_rejects_oversized_payload_len_before_payload_read() {
        let oversized_len = (rolla_protocol::MAX_FRAME_PAYLOAD_LEN + 1) as u32;

        let mut bytes = Vec::new();
        bytes.extend_from_slice(&1u16.to_be_bytes());
        bytes.push(FrameKind::TestMessage.as_u8());
        bytes.extend_from_slice(&oversized_len.to_be_bytes());

        let mut reader = std::io::Cursor::new(bytes);

        let result = read_frame_from(&mut reader);

        match result {
            Err(TransportError::Protocol(ProtocolError::OversizedFramePayload { len, max })) => {
                assert_eq!(len, rolla_protocol::MAX_FRAME_PAYLOAD_LEN + 1);
                assert_eq!(max, rolla_protocol::MAX_FRAME_PAYLOAD_LEN);
            }
            other => panic!("expected oversized payload error, got {:?}", other),
        }
    }

    #[test]
    fn write_then_read_frame_round_trips_in_memory() {
        let frame = Frame::new(FrameKind::TestMessage, vec![104, 105]).unwrap();

        let mut bytes = Vec::new();
        write_frame_to(&mut bytes, &frame).unwrap();

        let mut reader = std::io::Cursor::new(bytes);
        let decoded = read_frame_from(&mut reader).unwrap();

        assert_eq!(decoded, frame);
    }
}
