mod errors;
mod frame;
mod version;

pub use errors::ProtocolError;
pub use frame::{
    FRAME_HEADER_LEN, FRAME_KIND_LEN, FRAME_PAYLOAD_LEN_LEN, Frame, FrameKind,
    MAX_FRAME_PAYLOAD_LEN, PROTOCOL_VERSION_LEN,
};
pub use version::{ProtocolVersion, CURRENT_PROTOCOL_VERSION};
