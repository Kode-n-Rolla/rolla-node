const VERSION: &str = env!("CARGO_PKG_VERSION");
const DEFAULT_LISTEN_PORT: u16 = 0;

#[derive(Debug, PartialEq, Eq)]
enum Command {
    Help,
    Version,
    Listen { address: Option<String> },
    Dial { address: String, message: String },
}

#[derive(Debug, PartialEq, Eq)]
pub enum CliError {
    UnknownCommand(String),
    MissingArgument(&'static str),
    UnexpectedArgument(String),
}

fn parse_args(args: impl IntoIterator<Item = String>) -> Result<Command, CliError> {
    let mut args = args.into_iter();

    match args.next().as_deref() {
        None => Ok(Command::Help),
        Some("-h" | "--help") => match args.next() {
            Some(arg) => Err(CliError::UnexpectedArgument(arg)),
            None => Ok(Command::Help),
        },

        Some("-V" | "--version") => match args.next() {
            Some(arg) => Err(CliError::UnexpectedArgument(arg)),
            None => Ok(Command::Version),
        },

        Some("listen") => {
            let address = args.next();

            match args.next() {
                Some(extra) => Err(CliError::UnexpectedArgument(extra)),
                None => Ok(Command::Listen { address }),
            }
        }
        Some("dial") => {
            let address = args.next().ok_or(CliError::MissingArgument("address"))?;
            let message = args.next().ok_or(CliError::MissingArgument("message"))?;

            match args.next() {
                Some(extra) => Err(CliError::UnexpectedArgument(extra)),
                None => Ok(Command::Dial { address, message }),
            }
        }
        Some(other) => Err(CliError::UnknownCommand(other.to_owned())),
    }
}

fn print_help() {
    println!(
        "\
rolla-node {VERSION}

USAGE:
    rolla-node [OPTIONS]
    rolla-node listen [address]
    rolla-node dial <address> <message>

COMMANDS:
    listen [address]            Listening
    dial <address> <message>    Send a test message to a peer

OPTIONS:
    -h, --help            Print help
    -V, --version         Print version
"
    );
}

fn print_version() {
    println!("rolla-node {}", VERSION);
}

fn listen(address: Option<String>) {
    let address = match resolve_listen_address(address) {
        Ok(addr) => addr,
        Err(error) => {
            eprintln!("invalid listen address: {error}");
            return;
        }
    };

    match crate::tcp::bind_listener(address) {
        Ok(listener) => match listener.local_addr() {
            Ok(local_addr) => {
                println!("listening on {local_addr}");

                match listener.accept() {
                    Ok((stream, peer_addr)) => {
                        handle_incoming_stream(stream, peer_addr);
                    }
                    Err(error) => {
                        eprintln!("failed to accept connection: {error}");
                    }
                }
            }
            Err(error) => {
                eprintln!("failed to get local address: {error}");
            }
        },
        Err(error) => {
            eprintln!("failed to listen: {error}");
        }
    }
}

fn handle_incoming_stream(mut stream: std::net::TcpStream, peer_addr: std::net::SocketAddr) {
    println!("accepted connection from {peer_addr}");

    match crate::tcp::read_frame(&mut stream) {
        Ok(frame) => match std::str::from_utf8(frame.payload()) {
            Ok(text) => println!("received message: {text}"),
            Err(_) => println!("received non-UTF-8 payload"),
        },
        Err(error) => {
            eprintln!("failed to read frame: {error}");
        }
    }
}

fn resolve_listen_address(
    address: Option<String>,
) -> Result<std::net::SocketAddr, std::net::AddrParseError> {
    match address {
        Some(addr) => addr.parse(),
        None => Ok(std::net::SocketAddr::from((
            [127, 0, 0, 1],
            DEFAULT_LISTEN_PORT,
        ))),
    }
}

fn dial(address: String, message: String) {
    match std::net::TcpStream::connect(&address) {
        Ok(stream) => {
            println!("connected to {address}");
            send_test_message(stream, &address, message);
        }
        Err(error) => {
            eprintln!("failed to connect to {address}: {error}");
        }
    }
}

fn create_test_frame(
    message: String,
) -> Result<rolla_protocol::Frame, rolla_protocol::ProtocolError> {
    rolla_protocol::Frame::new(rolla_protocol::FrameKind::TestMessage, message.into_bytes())
}

fn send_test_message(mut stream: std::net::TcpStream, address: &str, message: String) {
    let frame = match create_test_frame(message) {
        Ok(frame) => frame,
        Err(error) => {
            eprintln!("failed to create frame: {error:?}");
            return;
        }
    };

    match crate::tcp::write_frame(&mut stream, &frame) {
        Ok(()) => {
            println!("sent test frame to {address}");
        }
        Err(error) => {
            eprintln!("failed to send test frame to {address}: {error}");
        }
    }
}

pub fn run(args: impl IntoIterator<Item = String>) -> Result<(), CliError> {
    match parse_args(args)? {
        Command::Help => print_help(),
        Command::Version => print_version(),
        Command::Listen { address } => listen(address),
        Command::Dial { address, message } => dial(address, message),
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_args_prints_help() {
        let args = Vec::<String>::new();

        assert_eq!(parse_args(args), Ok(Command::Help));
    }

    #[test]
    fn parser_help_flags() {
        assert_eq!(parse_args(["--help".to_owned()]), Ok(Command::Help));
        assert_eq!(parse_args(["-h".to_owned()]), Ok(Command::Help));
    }

    #[test]
    fn parser_version_flags() {
        assert_eq!(parse_args(["--version".to_owned()]), Ok(Command::Version));
        assert_eq!(parse_args(["-V".to_owned()]), Ok(Command::Version));
    }

    #[test]
    fn parser_listen_flags() {
        assert_eq!(
            parse_args(["listen".to_owned()]),
            Ok(Command::Listen { address: None })
        );
    }

    #[test]
    fn parser_dial_flags() {
        assert_eq!(
            parse_args([
                "dial".to_owned(),
                "127.0.0.1:9000".to_owned(),
                "hello world".to_owned()
            ],),
            Ok(Command::Dial {
                address: "127.0.0.1:9000".to_owned(),
                message: "hello world".to_owned(),
            })
        );

        assert_eq!(
            parse_args(["dial".to_owned()]),
            Err(CliError::MissingArgument("address"))
        );

        assert_eq!(
            parse_args(["dial".to_owned(), "127.0.0.1:9000".to_owned()]),
            Err(CliError::MissingArgument("message"))
        );
    }

    #[test]
    fn rejects_unknown_command() {
        assert_eq!(
            parse_args(["test".to_owned()]),
            Err(CliError::UnknownCommand("test".to_owned()))
        )
    }

    #[test]
    fn reject_unexpected_argument() {
        assert_eq!(
            parse_args(["--help".to_owned(), "unexpected_arg".to_owned()]),
            Err(CliError::UnexpectedArgument("unexpected_arg".to_owned()))
        );
        assert_eq!(
            parse_args(["-h".to_owned(), "unexpected_arg".to_owned()]),
            Err(CliError::UnexpectedArgument("unexpected_arg".to_owned()))
        );

        assert_eq!(
            parse_args(["--version".to_owned(), "unexpected_arg".to_owned()]),
            Err(CliError::UnexpectedArgument("unexpected_arg".to_owned()))
        );
        assert_eq!(
            parse_args(["-V".to_owned(), "unexpected_arg".to_owned()]),
            Err(CliError::UnexpectedArgument("unexpected_arg".to_owned()))
        );

        assert_eq!(
            parse_args([
                "listen".to_owned(),
                "127.0.0.1".to_owned(),
                "unexpected_arg".to_owned()
            ]),
            Err(CliError::UnexpectedArgument("unexpected_arg".to_owned()))
        );

        assert_eq!(
            parse_args([
                "dial".to_owned(),
                "127.0.0.1:9000".to_owned(),
                "hello world".to_owned(),
                "unexpected_arg".to_owned()
            ]),
            Err(CliError::UnexpectedArgument("unexpected_arg".to_owned()))
        );
    }

    #[test]
    fn create_test_frame_rejects_oversized_message() {
        let message = "a".repeat(rolla_protocol::MAX_FRAME_PAYLOAD_LEN + 1);

        let result = create_test_frame(message);

        assert_eq!(
            result,
            Err(rolla_protocol::ProtocolError::OversizedFramePayload {
                len: rolla_protocol::MAX_FRAME_PAYLOAD_LEN + 1,
                max: rolla_protocol::MAX_FRAME_PAYLOAD_LEN
            })
        );
    }

    #[test]
    fn resolve_listen_address_uses_default_when_missing() {
        let address = resolve_listen_address(None).unwrap();

        assert_eq!(
            address,
            std::net::SocketAddr::from(([127, 0, 0, 1], DEFAULT_LISTEN_PORT))
        );
    }

    #[test]
    fn resolve_listen_address_uses_provided_address() {
        let address = resolve_listen_address(Some("127.0.0.1:9000".to_owned())).unwrap();

        assert_eq!(address, std::net::SocketAddr::from(([127, 0, 0, 1], 9000)));
    }

    #[test]
    fn resolve_listen_address_rejects_invalid_address() {
        let result = resolve_listen_address(Some("invalid-address".to_owned()));

        assert!(result.is_err());
    }
}
